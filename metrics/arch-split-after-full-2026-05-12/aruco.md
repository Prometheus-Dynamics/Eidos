# Eidos aruco Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 909 ns | 0 | 2281188.12 | 9.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 685 ns | 0 | 3027153.28 | 6.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 641 ns | 0 | 3234945.40 | 6.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 712 ns | 0 | 2912359.55 | 7.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 764 ns | 0 | 2714136.13 | 7.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 740 ns | 0 | 2802162.16 | 7.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 748 ns | 0 | 2772192.51 | 7.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 725 ns | 0 | 2860137.93 | 7.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 718 ns | 0 | 2888022.28 | 7.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 735 ns | 0 | 2821224.49 | 7.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1681751.82 | 12.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1820544.34 | 11.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1835044.25 | 11.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1749873.42 | 11.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1423198.35 | 14.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1474822.19 | 14.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.72 us | 0 | 1205581.40 | 17.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.43 us | 0 | 1450069.93 | 14.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1349121.67 | 15.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1679028.34 | 12.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 480 ns | 0 | 4320000.00 | 4.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 942 ns | 0 | 2201273.89 | 9.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 846 ns | 0 | 2451063.83 | 8.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 680 ns | 0 | 3049411.76 | 6.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 707 ns | 0 | 2932956.15 | 7.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1974857.14 | 10.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1694117.65 | 12.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1831802.12 | 11.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 899 ns | 0 | 2306562.85 | 8.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 723 ns | 0 | 2868049.79 | 7.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 733 ns | 0 | 2828922.24 | 7.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.52 us | 0 | 1364210.53 | 15.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.51 us | 0 | 1372336.20 | 15.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.36 us | 0 | 1523585.60 | 13.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1822144.11 | 11.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.43 us | 0 | 1450069.93 | 14.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.92 us | 0 | 1080000.00 | 19.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.71 us | 0 | 1214762.74 | 17.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.18 us | 0 | 950320.81 | 21.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1286352.36 | 16.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.87 us | 0 | 1110658.81 | 18.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 us | 0 | 1016470.59 | 20.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 522 ns | 0 | 3972413.79 | 5.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2013203.88 | 10.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 892 ns | 0 | 2324663.68 | 8.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 756 ns | 0 | 2742857.14 | 7.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 669 ns | 0 | 3099551.57 | 6.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1314068.44 | 15.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 954 ns | 0 | 2173584.91 | 9.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 819 ns | 0 | 2531868.13 | 8.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 814 ns | 0 | 2547420.15 | 8.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 742 ns | 0 | 2794609.16 | 7.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.81 us | 0 | 1142479.34 | 18.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1294382.02 | 16.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1312405.06 | 15.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1585321.10 | 13.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.67 us | 0 | 1241676.65 | 16.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.51 us | 0 | 1376892.43 | 15.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.69 us | 0 | 1227708.70 | 16.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1580487.80 | 13.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.74 us | 0 | 1191724.14 | 17.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.88 us | 0 | 1104153.35 | 18.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 us | 0 | 1097142.86 | 18.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.65 us | 0 | 1254446.46 | 16.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 476 ns | 0 | 4356302.52 | 4.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 909 ns | 0 | 2281188.12 | 9.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 800 ns | 0 | 2592000.00 | 8.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 749 ns | 0 | 2768491.32 | 7.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.07 us | 0 | 1932525.63 | 10.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1533727.81 | 13.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1999614.27 | 10.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2017120.62 | 10.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2069461.08 | 10.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 969 ns | 0 | 2139938.08 | 9.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2023024.39 | 10.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 946 ns | 0 | 2191966.17 | 9.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1479029.96 | 14.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1502608.70 | 13.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1764765.96 | 11.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.34 us | 0 | 1545156.48 | 13.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1601235.52 | 12.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1607441.86 | 12.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1705263.16 | 12.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.25 us | 0 | 1657553.96 | 12.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1695502.86 | 12.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1613696.50 | 12.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 485 ns | 0 | 4275463.92 | 4.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 934 ns | 0 | 2220128.48 | 9.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 778 ns | 0 | 2665295.63 | 7.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 667 ns | 0 | 3108845.58 | 6.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 676 ns | 0 | 3067455.62 | 6.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 776 ns | 0 | 2672164.95 | 7.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 998 ns | 0 | 2077755.51 | 9.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1687225.39 | 12.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 836 ns | 0 | 2480382.78 | 8.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 934 ns | 0 | 2220128.48 | 9.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 908 ns | 0 | 2283700.44 | 9.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 726 ns | 0 | 2856198.35 | 7.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1692734.69 | 12.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1817353.20 | 11.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1826960.35 | 11.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1787586.21 | 11.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1508072.73 | 13.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.36 us | 0 | 1528076.64 | 13.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.89 us | 0 | 1095404.12 | 18.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1343005.18 | 15.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1307440.10 | 15.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.47 us | 0 | 1411572.50 | 14.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 482 ns | 0 | 4302074.69 | 4.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 956 ns | 0 | 2169037.66 | 9.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 892 ns | 0 | 2324663.68 | 8.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 807 ns | 0 | 2569516.73 | 8.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 667 ns | 0 | 3108845.58 | 6.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 758 ns | 0 | 2735620.05 | 7.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 957 ns | 0 | 2166771.16 | 9.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 757 ns | 0 | 2739233.82 | 7.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 773 ns | 0 | 2682535.58 | 7.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 754 ns | 0 | 2750132.63 | 7.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1820544.34 | 11.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1982409.18 | 10.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.42 us | 0 | 1465441.70 | 14.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1469596.03 | 14.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1758778.63 | 11.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1620000.00 | 12.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1585321.10 | 13.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.00 us | 0 | 1036800.00 | 20.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1439000.69 | 14.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1531462.33 | 13.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.53 us | 0 | 1352641.88 | 15.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1475871.89 | 14.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 494 ns | 0 | 4197570.85 | 4.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2019084.71 | 10.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 801 ns | 0 | 2588764.04 | 8.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 661 ns | 0 | 3137065.05 | 6.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 673 ns | 0 | 3081129.27 | 6.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 819 ns | 0 | 2531868.13 | 8.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1826960.35 | 11.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1967362.43 | 10.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.52 us | 0 | 1360629.92 | 15.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.62 us | 0 | 1276061.54 | 16.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 902 ns | 0 | 2298891.35 | 9.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.12 us | 0 | 1853083.11 | 11.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.79 us | 0 | 1155852.84 | 17.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1484323.55 | 13.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.45 us | 0 | 1427116.31 | 14.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.76 us | 0 | 1174844.19 | 17.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.71 us | 0 | 1215474.79 | 17.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1304971.68 | 15.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1561445.78 | 13.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.97 us | 0 | 1050988.34 | 19.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.51 us | 0 | 1370522.14 | 15.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.50 us | 0 | 1382400.00 | 15.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 485 ns | 0 | 4275463.92 | 4.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2071528.47 | 10.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
