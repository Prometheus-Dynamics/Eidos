# Eidos aruco Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 910 ns | 0 | 2278681.32 | 9.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 712 ns | 0 | 2912359.55 | 7.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 681 ns | 0 | 3044933.92 | 6.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 707 ns | 0 | 2932956.15 | 7.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1311574.95 | 15.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1567346.94 | 13.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 970 ns | 0 | 2137731.96 | 9.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1679028.34 | 12.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.15 us | 0 | 1798438.86 | 11.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 765 ns | 0 | 2710588.24 | 7.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1627629.51 | 12.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1838297.87 | 11.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1825352.11 | 11.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1841563.06 | 11.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1689975.55 | 12.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1689975.55 | 12.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1760271.65 | 11.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1598766.38 | 12.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.81 us | 0 | 1145635.36 | 18.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1639209.49 | 12.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 525 ns | 0 | 3949714.29 | 5.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1645714.29 | 12.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 794 ns | 0 | 2611586.90 | 7.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 657 ns | 0 | 3156164.38 | 6.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 683 ns | 0 | 3036017.57 | 6.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.36 us | 0 | 1520234.60 | 13.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1423198.35 | 14.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1562622.46 | 13.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1630188.68 | 12.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.25 us | 0 | 1657553.96 | 12.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1745454.55 | 11.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1763265.31 | 11.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.48 us | 0 | 1402977.00 | 14.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1306616.26 | 15.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.15 us | 0 | 1796880.42 | 11.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1748397.98 | 11.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1569719.91 | 13.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1715136.48 | 12.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1666881.03 | 12.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.02 us | 0 | 1028571.43 | 20.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.80 us | 0 | 1153923.21 | 17.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.69 us | 0 | 1224085.01 | 16.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 506 ns | 0 | 4098023.72 | 5.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1993846.15 | 10.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 820 ns | 0 | 2528780.49 | 8.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 678 ns | 0 | 3058407.08 | 6.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 703 ns | 0 | 2949644.38 | 7.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 751 ns | 0 | 2761118.51 | 7.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 993 ns | 0 | 2088217.52 | 9.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1835044.25 | 11.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2003478.26 | 10.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 989 ns | 0 | 2096663.30 | 9.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 994 ns | 0 | 2086116.70 | 9.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1741057.93 | 11.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.57 us | 0 | 1324137.93 | 15.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1537138.62 | 13.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1708072.49 | 12.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.47 us | 0 | 1406784.26 | 14.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.75 us | 0 | 1186949.06 | 17.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1291962.62 | 16.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.43 us | 0 | 1455157.89 | 14.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1506976.74 | 13.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.50 us | 0 | 1378723.40 | 15.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1314901.71 | 15.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 476 ns | 0 | 4356302.52 | 4.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 994 ns | 0 | 2086116.70 | 9.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 828 ns | 0 | 2504347.83 | 8.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 703 ns | 0 | 2949644.38 | 7.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 741 ns | 0 | 2798380.57 | 7.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1578082.19 | 13.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 922 ns | 0 | 2249023.86 | 9.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 756 ns | 0 | 2742857.14 | 7.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.17 us | 0 | 1776863.75 | 11.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.09 us | 0 | 1897163.77 | 10.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.09 us | 0 | 1898901.10 | 10.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 908 ns | 0 | 2283700.44 | 9.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1676313.66 | 12.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.10 us | 0 | 1891970.80 | 10.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.12 us | 0 | 1856401.07 | 11.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1703861.96 | 12.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.49 us | 0 | 1395423.96 | 14.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1417361.59 | 14.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.69 us | 0 | 1227708.70 | 16.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.47 us | 0 | 1408695.65 | 14.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.53 us | 0 | 1357956.78 | 15.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.53 us | 0 | 1357068.06 | 15.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 467 ns | 0 | 4440256.96 | 4.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2026979.47 | 10.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 846 ns | 0 | 2451063.83 | 8.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 678 ns | 0 | 3058407.08 | 6.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 698 ns | 0 | 2970773.64 | 6.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 746 ns | 0 | 2779624.66 | 7.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 753 ns | 0 | 2753784.86 | 7.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 750 ns | 0 | 2764800.00 | 7.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 751 ns | 0 | 2761118.51 | 7.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 942 ns | 0 | 2201273.89 | 9.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1754314.72 | 11.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2021052.63 | 10.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.39 us | 0 | 1492872.57 | 13.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1607441.86 | 12.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1818947.37 | 11.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1593850.88 | 13.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1564981.13 | 13.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.37 us | 0 | 1512472.65 | 13.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.45 us | 0 | 1426134.80 | 14.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.34 us | 0 | 1547462.69 | 13.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1566163.14 | 13.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1604953.56 | 12.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 450 ns | 0 | 4608000.00 | 4.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 941 ns | 0 | 2203613.18 | 9.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 843 ns | 0 | 2459786.48 | 8.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 688 ns | 0 | 3013953.49 | 6.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 673 ns | 0 | 3081129.27 | 6.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 731 ns | 0 | 2836662.11 | 7.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 803 ns | 0 | 2582316.31 | 8.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 721 ns | 0 | 2876005.55 | 7.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 733 ns | 0 | 2828922.24 | 7.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 737 ns | 0 | 2813568.52 | 7.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 770 ns | 0 | 2692987.01 | 7.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 733 ns | 0 | 2828922.24 | 7.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1534863.06 | 13.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1477975.77 | 14.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1648330.68 | 12.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1486451.61 | 13.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.52 us | 0 | 1365108.62 | 15.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.36 us | 0 | 1529203.54 | 13.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1679028.34 | 12.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1790673.58 | 11.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1709480.63 | 12.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1715136.48 | 12.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 465 ns | 0 | 4459354.84 | 4.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 988 ns | 0 | 2098785.43 | 9.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 863 ns | 0 | 2402781.00 | 8.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 692 ns | 0 | 2996531.79 | 6.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 696 ns | 0 | 2979310.34 | 6.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 792 ns | 0 | 2618181.82 | 7.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 899 ns | 0 | 2306562.85 | 8.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 887 ns | 0 | 2337767.76 | 8.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1299248.12 | 15.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1825352.11 | 11.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.25 us | 0 | 1652270.92 | 12.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.04 us | 0 | 2001544.40 | 10.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1534863.06 | 13.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1754314.72 | 11.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.11 us | 0 | 1868108.11 | 11.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.42 us | 0 | 1459254.05 | 14.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.67 us | 0 | 1239450.09 | 16.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1503698.33 | 13.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.42 us | 0 | 1460281.69 | 14.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 us | 0 | 1045161.29 | 19.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.52 us | 0 | 1363313.61 | 15.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.57 us | 0 | 1323292.92 | 15.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 472 ns | 0 | 4393220.34 | 4.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 969 ns | 0 | 2139938.08 | 9.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
