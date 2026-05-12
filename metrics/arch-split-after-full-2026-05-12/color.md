# Eidos color Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 951.41 us | 0 | 2179.50 | 9.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 936.23 us | 0 | 2214.84 | 9.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 895.04 us | 0 | 2316.77 | 8.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 882.90 us | 0 | 2348.61 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 792.23 us | 0 | 2617.42 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 800.75 us | 0 | 2589.58 | 8.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 792.01 us | 0 | 2618.14 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 792.88 us | 0 | 2615.27 | 7.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 878.38 us | 0 | 2360.70 | 8.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 865.71 us | 0 | 2395.26 | 8.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 822.47 us | 0 | 2521.19 | 8.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 818.79 us | 0 | 2532.50 | 8.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 583.10 | 35.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.78 | 34.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 580.40 | 35.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.73 | 36.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.30 | 36.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.55 | 34.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.43 ms | 1 | 604.33 | 34.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.26 | 34.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 586.67 | 35.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.80 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 586.72 | 35.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 592.94 | 34.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 80.56 us | 0 | 25739.18 | 805.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 79.73 us | 0 | 26007.45 | 797.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 997.48 | 20.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.16 ms | 1 | 960.68 | 21.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 831.83 | 24.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 862.56 | 24.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 845.05 | 24.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 829.80 | 24.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 844.59 | 24.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.29 | 24.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 711.78 us | 0 | 2913.24 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 712.43 us | 0 | 2910.58 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 710.82 us | 0 | 2917.19 | 7.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 733.96 us | 0 | 2825.21 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 719.78 us | 0 | 2880.88 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 720.15 us | 0 | 2879.41 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.88 | 19.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.57 | 19.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.07 | 19.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1035.02 | 20.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 773.41 | 26.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 764.55 | 27.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1719.44 | 12.06 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1721.57 | 12.04 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1723.85 | 12.03 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1682.31 | 12.33 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.25 ms | 0 | 1662.29 | 12.47 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.28 ms | 0 | 1620.14 | 12.80 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 401.44 | 51.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.24 ms | 2 | 395.48 | 52.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 399.09 | 51.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.45 | 52.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.07 | 72.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.51 | 73.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 910.01 | 22.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 931.76 | 22.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 909.69 | 22.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 929.54 | 22.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 770.81 | 26.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 772.30 | 26.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.35 us | 0 | 2846.99 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 710.24 us | 0 | 2919.59 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 712.63 us | 0 | 2909.77 | 7.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 709.79 us | 0 | 2921.42 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 710.46 us | 0 | 2918.68 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 711.16 us | 0 | 2915.82 | 7.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1554.48 | 13.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.36 ms | 0 | 1525.03 | 13.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.36 ms | 0 | 1525.43 | 13.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1541.26 | 13.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1419.78 | 14.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1442.93 | 14.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.05 ms | 1 | 680.08 | 30.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.05 ms | 1 | 680.97 | 30.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.27 | 31.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.17 ms | 1 | 654.64 | 31.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.15 | 78.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.59 | 73.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 285.02 | 72.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.30 | 73.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.76 ms | 3 | 267.16 | 77.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.29 | 73.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.06 | 74.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.74 ms | 3 | 267.90 | 77.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.61 ms | 3 | 272.40 | 76.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.85 ms | 3 | 264.30 | 78.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.35 | 72.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.97 | 72.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.47 | 66.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.27 | 67.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.87 ms | 2 | 353.20 | 58.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.78 ms | 2 | 358.66 | 57.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.58 ms | 3 | 314.98 | 65.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.70 ms | 2 | 364.05 | 56.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.46 ms | 3 | 320.86 | 64.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 353.74 | 58.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.51 | 57.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.63 | 56.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 839.18 | 24.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.52 | 24.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.02 | 48.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.65 | 49.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.38 | 58.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.20 ms | 1 | 944.54 | 21.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.40 | 48.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 834.67 | 24.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.87 | 44.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 461.04 | 44.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.49 | 44.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 449.13 | 46.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 448.97 | 46.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.80 | 49.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.07 | 48.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.54 | 47.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.75 ms | 2 | 436.71 | 47.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.04 | 48.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.45 | 70.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.83 | 71.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.55 | 70.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.04 ms | 3 | 294.75 | 70.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.02 ms | 3 | 295.58 | 70.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.76 ms | 3 | 306.96 | 67.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 8.12 ms | 3 | 255.47 | 81.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.79 ms | 3 | 266.05 | 77.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.88 ms | 3 | 263.16 | 78.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.40 | 76.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.63 ms | 3 | 312.70 | 66.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.42 ms | 3 | 322.91 | 64.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.15 | 67.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.58 ms | 3 | 314.94 | 65.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.12 | 66.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.65 | 64.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.62 | 72.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.15 ms | 3 | 289.91 | 71.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.42 | 74.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.20 | 69.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 53.23 us | 0 | 38956.21 | 532.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 54.30 us | 0 | 38184.33 | 543.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.98 | 39.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.00 | 35.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.28 | 39.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 582.33 | 35.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.41 | 39.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 588.23 | 35.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 529.95 | 39.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.71 | 35.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.94 | 41.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.78 | 38.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 495.42 | 41.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.78 | 38.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 60.26 us | 0 | 34410.89 | 602.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 51.63 us | 0 | 40158.81 | 516.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.60 | 38.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.75 | 35.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.41 | 38.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.69 | 35.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.77 | 38.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 586.17 | 35.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.65 | 38.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.01 | 35.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 495.45 | 41.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.61 | 38.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 506.00 | 40.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 532.18 | 38.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 57.39 us | 0 | 36133.62 | 573.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 54.39 us | 0 | 38124.66 | 543.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.22 ms | 3 | 333.17 | 62.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.80 | 49.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.07 ms | 2 | 341.63 | 60.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.72 | 49.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.15 ms | 2 | 337.29 | 61.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.43 | 50.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.45 | 61.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.62 | 49.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.97 ms | 2 | 347.47 | 59.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.41 | 50.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.95 ms | 2 | 348.34 | 59.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.38 | 50.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 52.57 us | 0 | 39444.55 | 525.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 56.52 us | 0 | 36689.20 | 565.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.18 | 56.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.04 ms | 2 | 411.59 | 50.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.12 | 56.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.58 | 49.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.61 ms | 2 | 369.68 | 56.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.92 | 49.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.64 ms | 2 | 367.85 | 56.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.78 | 49.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.82 ms | 2 | 356.36 | 58.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.40 | 50.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.93 ms | 2 | 349.92 | 59.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 409.29 | 50.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.41 | 48.86 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.43 | 49.20 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 881.67 us | 0 | 2351.91 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 909.23 us | 0 | 2280.60 | 9.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 914.35 us | 0 | 2267.84 | 9.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 891.23 us | 0 | 2326.66 | 8.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 809.31 us | 0 | 2562.18 | 8.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 831.21 us | 0 | 2494.68 | 8.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 843.06 us | 0 | 2459.60 | 8.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 808.23 us | 0 | 2565.62 | 8.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 891.99 us | 0 | 2324.70 | 8.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 857.91 us | 0 | 2417.02 | 8.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 833.36 us | 0 | 2488.24 | 8.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 852.04 us | 0 | 2433.69 | 8.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.79 | 34.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.25 | 34.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.85 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 580.38 | 35.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 583.48 | 35.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.40 | 34.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.78 | 34.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.14 | 34.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.42 | 34.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 596.83 | 34.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.39 | 34.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.47 | 35.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 74.63 us | 0 | 27785.82 | 746.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 77.37 us | 0 | 26801.43 | 773.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.27 | 20.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1013.74 | 20.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 872.28 | 23.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 846.98 | 24.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 828.01 | 25.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 849.98 | 24.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 859.70 | 24.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 867.03 | 23.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.70 us | 0 | 2845.60 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 710.03 us | 0 | 2920.45 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 713.26 us | 0 | 2907.20 | 7.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 710.87 us | 0 | 2916.98 | 7.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 723.92 us | 0 | 2864.39 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 732.67 us | 0 | 2830.19 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1040.92 | 19.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1025.78 | 20.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1051.23 | 19.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.71 | 19.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.99 | 26.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 775.05 | 26.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1186.32 | 17.48 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1194.30 | 17.36 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1196.12 | 17.34 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1196.30 | 17.33 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.75 ms | 0 | 1186.37 | 17.48 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1158.45 | 17.90 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.28 | 51.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.31 | 52.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.89 | 52.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.82 | 52.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.30 ms | 3 | 283.87 | 73.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.37 | 72.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 924.89 | 22.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.31 ms | 1 | 897.61 | 23.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 918.65 | 22.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 917.43 | 22.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 754.21 | 27.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.70 ms | 1 | 767.81 | 27.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 713.58 us | 0 | 2905.92 | 7.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 731.43 us | 0 | 2834.99 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 733.23 us | 0 | 2828.03 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 712.30 us | 0 | 2911.11 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 714.34 us | 0 | 2902.83 | 7.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 749.95 us | 0 | 2765.00 | 7.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1555.08 | 13.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1555.45 | 13.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1550.54 | 13.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1541.57 | 13.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1457.15 | 14.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.47 ms | 0 | 1411.71 | 14.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.04 ms | 1 | 681.25 | 30.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.37 | 30.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.02 ms | 1 | 685.80 | 30.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.03 ms | 1 | 683.73 | 30.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 15.89 ms | 7 | 130.48 | 158.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 15.52 ms | 7 | 133.63 | 155.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 15.24 ms | 7 | 136.07 | 152.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 15.40 ms | 7 | 134.63 | 154.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 14.51 ms | 6 | 142.89 | 145.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 15.27 ms | 7 | 135.82 | 152.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 15.14 ms | 7 | 136.95 | 151.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 16.03 ms | 7 | 129.38 | 160.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 15.27 ms | 7 | 135.78 | 152.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 16.64 ms | 8 | 124.63 | 166.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 14.70 ms | 7 | 141.04 | 147.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 14.47 ms | 6 | 143.29 | 144.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 14.71 ms | 7 | 140.97 | 147.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 14.55 ms | 7 | 142.47 | 145.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 14.30 ms | 6 | 145.01 | 143.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 14.46 ms | 6 | 143.39 | 144.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 14.38 ms | 6 | 144.23 | 143.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 14.11 ms | 6 | 147.01 | 141.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 14.42 ms | 6 | 143.85 | 144.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 15.02 ms | 7 | 138.09 | 150.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.42 | 57.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.67 ms | 2 | 365.91 | 56.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 819.45 | 25.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.58 ms | 1 | 804.97 | 25.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.12 | 49.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.47 | 48.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.67 | 57.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.17 ms | 1 | 956.00 | 21.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.33 | 49.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.54 ms | 1 | 816.87 | 25.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.37 ms | 5 | 167.59 | 123.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.27 ms | 5 | 169.02 | 122.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.43 ms | 5 | 166.85 | 124.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.68 ms | 6 | 163.47 | 126.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.43 ms | 5 | 166.83 | 124.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.48 ms | 6 | 166.10 | 124.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 12.13 ms | 5 | 170.92 | 121.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 12.52 ms | 6 | 165.59 | 125.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 12.23 ms | 5 | 169.56 | 122.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.44 | 124.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.46 ms | 3 | 277.97 | 74.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.50 ms | 3 | 276.40 | 75.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 281.02 | 73.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.17 | 73.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.62 ms | 3 | 272.30 | 76.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.36 | 73.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.96 | 84.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 8.58 ms | 4 | 241.70 | 85.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 8.37 ms | 4 | 247.78 | 83.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 8.63 ms | 4 | 240.35 | 86.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 23.15 ms | 11 | 89.56 | 231.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 23.06 ms | 11 | 89.92 | 230.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 22.48 ms | 10 | 92.24 | 224.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 22.36 ms | 10 | 92.73 | 223.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 22.59 ms | 10 | 91.81 | 225.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 22.33 ms | 10 | 92.84 | 223.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 24.38 ms | 11 | 85.04 | 243.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 26.11 ms | 12 | 79.43 | 261.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 24.48 ms | 11 | 84.69 | 244.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 24.20 ms | 11 | 85.69 | 241.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 65.20 us | 0 | 31802.71 | 652.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 99.48 us | 0 | 20844.60 | 994.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.93 ms | 1 | 527.60 | 39.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.63 | 35.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.21 | 38.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.47 | 36.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.93 ms | 1 | 527.07 | 39.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 577.13 | 35.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.20 | 38.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.77 | 35.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.17 ms | 2 | 497.78 | 41.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.49 | 39.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 494.91 | 41.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.50 | 39.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 80.97 us | 0 | 25608.22 | 809.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 51.77 us | 0 | 40057.95 | 517.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.25 | 40.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 581.83 | 35.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 529.71 | 39.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.88 | 36.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.89 | 38.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.68 ms | 1 | 563.45 | 36.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.66 | 40.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.66 ms | 1 | 566.55 | 36.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 495.38 | 41.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 536.65 | 38.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.00 | 40.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.90 | 39.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 52.81 us | 0 | 39268.26 | 528.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 53.47 us | 0 | 38782.08 | 534.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.12 ms | 2 | 338.57 | 61.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.09 | 49.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.18 ms | 2 | 335.53 | 61.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.25 | 49.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.36 ms | 3 | 325.80 | 63.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.78 | 49.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.18 ms | 2 | 335.53 | 61.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.47 | 49.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.97 ms | 2 | 347.51 | 59.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 401.75 | 51.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.97 ms | 2 | 347.38 | 59.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.91 | 51.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 74.70 us | 0 | 27759.41 | 746.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 63.58 us | 0 | 32616.59 | 635.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.68 ms | 2 | 365.30 | 56.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.83 | 49.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.35 | 55.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.97 | 49.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.59 ms | 2 | 370.71 | 55.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.88 | 49.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.62 | 55.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.63 | 49.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.55 ms | 2 | 373.60 | 55.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.04 ms | 2 | 411.46 | 50.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.71 ms | 2 | 363.24 | 57.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.30 | 50.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.29 | 48.99 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.87 | 48.58 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 890.34 us | 0 | 2329.01 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 885.69 us | 0 | 2341.21 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 885.55 us | 0 | 2341.59 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 921.11 us | 0 | 2251.20 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 823.46 us | 0 | 2518.15 | 8.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 839.47 us | 0 | 2470.14 | 8.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 791.68 us | 0 | 2619.22 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 828.58 us | 0 | 2502.59 | 8.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 889.58 us | 0 | 2330.99 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 860.99 us | 0 | 2408.38 | 8.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 855.26 us | 0 | 2424.52 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 817.97 us | 0 | 2535.05 | 8.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.85 | 35.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 569.31 | 36.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.25 | 34.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.97 | 34.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 579.96 | 35.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.09 | 34.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.78 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.50 | 34.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.63 | 34.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.65 | 34.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.02 | 34.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 586.15 | 35.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 78.70 us | 0 | 26349.16 | 786.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 77.28 us | 0 | 26831.95 | 772.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 998.42 | 20.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 983.56 | 21.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 854.72 | 24.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.65 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 849.82 | 24.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 857.86 | 24.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.03 | 24.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.64 | 23.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 722.88 us | 0 | 2868.53 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 728.50 us | 0 | 2846.39 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 715.65 us | 0 | 2897.51 | 7.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 735.57 us | 0 | 2819.06 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 726.91 us | 0 | 2852.61 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 720.91 us | 0 | 2876.36 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.86 ms | 0 | 1115.13 | 18.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1149.68 | 18.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1143.77 | 18.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1142.95 | 18.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.64 | 24.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 861.63 | 24.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1795.27 | 11.55 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1812.83 | 11.44 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1727.35 | 12.00 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1808.31 | 11.47 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.19 ms | 0 | 1744.71 | 11.89 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1764.97 | 11.75 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.63 | 52.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.70 | 52.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.30 | 53.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.22 | 52.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 282.24 | 73.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 282.21 | 73.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.25 ms | 1 | 922.37 | 22.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 926.72 | 22.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 923.99 | 22.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 918.20 | 22.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.79 ms | 1 | 744.40 | 27.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.78 ms | 1 | 744.76 | 27.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.29 ms | 1 | 907.21 | 22.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 932.89 | 22.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.32 ms | 1 | 892.76 | 23.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 924.17 | 22.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 915.80 | 22.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 916.12 | 22.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1557.09 | 13.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1539.05 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1557.02 | 13.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.37 ms | 0 | 1511.80 | 13.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.51 ms | 0 | 1376.66 | 15.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.46 ms | 0 | 1416.22 | 14.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 708.05 | 29.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.99 ms | 1 | 693.10 | 29.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.99 ms | 1 | 692.98 | 29.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.13 | 28.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 382.03 | 54.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.55 ms | 2 | 373.90 | 55.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.64 ms | 2 | 367.47 | 56.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.64 | 53.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.79 ms | 2 | 358.21 | 57.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.80 ms | 2 | 357.24 | 58.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.00 ms | 2 | 345.35 | 60.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.56 ms | 2 | 373.08 | 55.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 357.16 | 58.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.74 ms | 2 | 361.14 | 57.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.13 | 42.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.71 | 40.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 488.23 | 42.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.23 ms | 2 | 490.16 | 42.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.17 ms | 2 | 497.42 | 41.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.85 | 41.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.26 | 40.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.15 | 39.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.22 | 41.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.50 | 40.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.65 ms | 2 | 367.26 | 56.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.14 | 57.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 823.49 | 25.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.58 ms | 1 | 804.35 | 25.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.28 | 49.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 416.88 | 49.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 353.84 | 58.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.18 ms | 1 | 952.33 | 21.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 428.99 | 48.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 819.55 | 25.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.46 | 41.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.13 | 40.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.67 | 40.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.10 | 40.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 479.45 | 43.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 467.73 | 44.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.86 | 45.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 455.12 | 45.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 449.07 | 46.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 454.33 | 45.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.19 ms | 2 | 334.73 | 61.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.11 ms | 2 | 339.32 | 61.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.05 ms | 2 | 342.86 | 60.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.21 ms | 2 | 334.18 | 62.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 286.78 | 72.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.28 ms | 3 | 329.99 | 62.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.94 | 74.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.23 | 73.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.13 ms | 3 | 290.80 | 71.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 278.94 | 74.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.75 | 47.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.73 | 47.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 442.91 | 46.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 449.13 | 46.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.65 | 47.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.16 | 46.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.13 ms | 2 | 404.00 | 51.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.40 | 53.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.12 ms | 2 | 404.64 | 51.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.82 | 54.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 52.86 us | 0 | 39228.15 | 528.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 53.73 us | 0 | 38589.37 | 537.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 532.14 | 38.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.67 ms | 1 | 565.47 | 36.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.09 | 38.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.41 | 35.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.63 | 38.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.30 | 35.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.89 | 38.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.38 | 35.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.15 | 40.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 536.90 | 38.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.91 | 41.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 536.71 | 38.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 52.60 us | 0 | 39425.05 | 525.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 61.70 us | 0 | 33607.23 | 617.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.02 | 39.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.32 | 35.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.44 | 38.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.62 | 35.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.97 | 38.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.06 | 35.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.24 | 38.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.41 | 35.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.76 | 42.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.74 | 38.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.22 | 40.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.60 | 38.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 52.70 us | 0 | 39343.52 | 527.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 60.24 us | 0 | 34419.45 | 602.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.35 | 60.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.33 | 49.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.06 ms | 2 | 342.36 | 60.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.98 | 50.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 333.09 | 62.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.31 | 50.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.18 ms | 2 | 335.75 | 61.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.85 | 49.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.35 | 60.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.26 | 50.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 6.10 ms | 2 | 339.76 | 61.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 410.08 | 50.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 57.75 us | 0 | 35904.63 | 577.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 53.31 us | 0 | 38896.29 | 533.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 357.04 | 58.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.89 | 50.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.40 | 55.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.98 | 49.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.66 ms | 2 | 366.06 | 56.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.69 | 49.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.68 ms | 2 | 365.16 | 56.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.52 | 49.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.48 | 55.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.90 | 50.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.19 | 56.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.58 | 50.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.49 | 48.51 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 426.13 | 48.66 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 922.91 us | 0 | 2246.80 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 891.75 us | 0 | 2325.31 | 8.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 895.79 us | 0 | 2314.84 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 918.83 us | 0 | 2256.80 | 9.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 798.24 us | 0 | 2597.73 | 7.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 793.67 us | 0 | 2612.68 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 809.61 us | 0 | 2561.23 | 8.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 821.06 us | 0 | 2525.52 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 855.77 us | 0 | 2423.07 | 8.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 884.01 us | 0 | 2345.68 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 829.35 us | 0 | 2500.28 | 8.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 818.54 us | 0 | 2533.30 | 8.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.98 | 34.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.30 | 35.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.22 | 35.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.98 | 34.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 593.04 | 34.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.42 | 34.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.57 | 34.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.68 | 34.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.34 | 34.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 586.46 | 35.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.06 | 34.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.51 | 34.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 80.75 us | 0 | 25678.30 | 807.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 79.91 us | 0 | 25950.17 | 799.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 991.56 | 20.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.57 | 20.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.53 | 24.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 877.94 | 23.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.89 | 24.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 857.26 | 24.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.11 | 24.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.78 | 24.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 707.59 us | 0 | 2930.51 | 7.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 742.90 us | 0 | 2791.23 | 7.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 742.08 us | 0 | 2794.32 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 711.69 us | 0 | 2913.61 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 770.54 us | 0 | 2691.09 | 7.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 723.59 us | 0 | 2865.71 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 764.68 | 27.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.63 ms | 1 | 788.07 | 26.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.61 ms | 1 | 794.76 | 26.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.60 ms | 1 | 796.96 | 26.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.11 ms | 1 | 666.50 | 31.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.28 | 30.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1192.21 | 17.39 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1191.10 | 17.41 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1178.52 | 17.59 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1170.90 | 17.71 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1080.14 | 19.20 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1034.21 | 20.05 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.27 | 52.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.26 ms | 2 | 394.38 | 52.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.42 | 52.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 393.04 | 52.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.17 | 72.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.84 | 72.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.76 ms | 1 | 750.23 | 27.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 756.33 | 27.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 764.75 | 27.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 749.75 | 27.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.27 ms | 1 | 634.93 | 32.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 648.58 | 31.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 664.95 us | 0 | 3118.43 | 6.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 666.39 us | 0 | 3111.68 | 6.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 672.72 us | 0 | 3082.40 | 6.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 687.83 us | 0 | 3014.70 | 6.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 683.36 us | 0 | 3034.43 | 6.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 665.60 us | 0 | 3115.39 | 6.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1554.49 | 13.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.36 ms | 0 | 1522.80 | 13.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.37 ms | 0 | 1514.85 | 13.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1557.41 | 13.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1460.29 | 14.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1464.39 | 14.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.87 ms | 1 | 722.51 | 28.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 703.67 | 29.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 714.72 | 29.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 714.36 | 29.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.19 ms | 2 | 335.22 | 61.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.19 ms | 2 | 334.99 | 61.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.63 | 64.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.48 ms | 3 | 320.16 | 64.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 332.94 | 62.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.34 ms | 3 | 327.01 | 63.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.61 ms | 3 | 313.69 | 66.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.16 ms | 2 | 336.73 | 61.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.62 | 66.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.51 ms | 3 | 318.71 | 65.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 3.82 ms | 1 | 543.21 | 38.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.84 | 38.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.96 | 39.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.82 | 39.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 510.06 | 40.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 502.80 | 41.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.59 | 40.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 3.78 ms | 1 | 548.55 | 37.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.46 | 40.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 557.96 | 37.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.71 ms | 2 | 363.33 | 57.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.51 | 57.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.57 ms | 1 | 807.99 | 25.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 831.55 | 24.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 418.10 | 49.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.48 | 48.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.43 | 57.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 963.05 | 21.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.96 | 48.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 822.42 | 25.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 487.64 | 42.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.28 ms | 2 | 484.88 | 42.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 481.69 | 43.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 478.27 | 43.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.35 ms | 2 | 476.87 | 43.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.23 | 44.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.74 | 44.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.01 | 44.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 456.13 | 45.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.83 | 44.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.79 | 68.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.35 | 67.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.75 ms | 3 | 307.10 | 67.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.14 | 68.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.67 | 69.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.59 ms | 3 | 314.45 | 65.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.55 | 76.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.79 ms | 3 | 266.05 | 77.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.81 ms | 3 | 265.43 | 78.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 271.14 | 76.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.73 ms | 2 | 438.31 | 47.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 442.37 | 46.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.71 ms | 2 | 440.26 | 47.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 448.56 | 46.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 448.01 | 46.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 442.36 | 46.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.52 | 51.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.06 | 53.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.73 | 51.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.84 | 53.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 51.04 us | 0 | 40624.57 | 510.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 61.37 us | 0 | 33786.29 | 613.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 536.28 | 38.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.16 | 35.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.81 | 38.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.19 | 35.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.62 | 38.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.21 | 35.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.73 | 39.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.39 | 36.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.25 | 40.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.40 | 38.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.23 ms | 2 | 490.78 | 42.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 536.87 | 38.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 59.18 us | 0 | 35040.64 | 591.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 55.39 us | 0 | 37434.33 | 553.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.09 | 38.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.46 | 35.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.51 | 40.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 582.57 | 35.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.63 | 39.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.60 ms | 1 | 575.67 | 36.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.33 | 39.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 575.14 | 36.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.98 | 41.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 541.58 | 38.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.24 | 40.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.48 | 42.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 105.45 us | 0 | 19663.92 | 1.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 57.99 us | 0 | 35756.04 | 579.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.32 ms | 3 | 328.16 | 63.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.31 | 49.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.05 ms | 2 | 342.95 | 60.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.93 | 49.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.27 ms | 3 | 330.93 | 62.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.35 | 50.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.17 ms | 2 | 335.98 | 61.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 414.13 | 50.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 6.08 ms | 2 | 341.26 | 60.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.45 | 50.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 6.02 ms | 2 | 344.31 | 60.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.90 | 51.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 66.15 us | 0 | 31348.83 | 661.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 51.95 us | 0 | 39919.15 | 519.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.68 ms | 2 | 365.29 | 56.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.71 | 49.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.76 ms | 2 | 359.69 | 57.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.56 | 50.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.59 ms | 2 | 370.99 | 55.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.26 | 49.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.59 ms | 2 | 371.04 | 55.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.50 | 50.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.51 ms | 2 | 376.20 | 55.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.97 | 50.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.74 ms | 2 | 361.12 | 57.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.30 | 50.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.12 | 48.32 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.37 | 48.63 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 894.40 us | 0 | 2318.43 | 8.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 890.42 us | 0 | 2328.78 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 885.18 us | 0 | 2342.58 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 889.25 us | 0 | 2331.84 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 800.30 us | 0 | 2591.04 | 8.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 823.17 us | 0 | 2519.04 | 8.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 796.04 us | 0 | 2604.88 | 7.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 795.62 us | 0 | 2606.25 | 7.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 873.91 us | 0 | 2372.78 | 8.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 881.20 us | 0 | 2353.14 | 8.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 826.14 us | 0 | 2509.99 | 8.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 833.45 us | 0 | 2487.97 | 8.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.66 | 34.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 583.81 | 35.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.85 | 35.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.64 | 34.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.62 | 34.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 598.43 | 34.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 592.18 | 35.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.87 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.76 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.50 | 35.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 578.36 | 35.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 583.01 | 35.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 79.99 us | 0 | 25923.56 | 799.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 74.44 us | 0 | 27857.11 | 744.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 991.09 | 20.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1009.34 | 20.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 846.65 | 24.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 868.42 | 23.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 854.96 | 24.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 834.97 | 24.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.58 ms | 1 | 804.47 | 25.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.20 | 24.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 713.07 us | 0 | 2907.99 | 7.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 712.38 us | 0 | 2910.79 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 709.63 us | 0 | 2922.10 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 716.93 us | 0 | 2892.33 | 7.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 722.66 us | 0 | 2869.41 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.26 us | 0 | 2847.35 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1156.17 | 17.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1155.09 | 17.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1152.28 | 18.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1150.92 | 18.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.65 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 871.85 | 23.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1791.83 | 11.57 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1835.71 | 11.30 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1769.56 | 11.72 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1806.04 | 11.48 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1797.78 | 11.53 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1787.01 | 11.60 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.44 | 51.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 397.21 | 52.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.64 | 52.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 398.13 | 52.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.31 ms | 3 | 283.81 | 73.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.37 | 73.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 907.98 | 22.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 930.79 | 22.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 925.85 | 22.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 928.73 | 22.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 772.56 | 26.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 765.62 | 27.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 691.31 us | 0 | 2999.54 | 6.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 688.75 us | 0 | 3010.68 | 6.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 677.05 us | 0 | 3062.69 | 6.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 674.09 us | 0 | 3076.14 | 6.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 701.94 us | 0 | 2954.09 | 7.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 681.01 us | 0 | 3044.88 | 6.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1539.05 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1549.03 | 13.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.37 ms | 0 | 1509.07 | 13.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.35 ms | 0 | 1539.06 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.47 ms | 0 | 1413.79 | 14.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.47 ms | 0 | 1410.99 | 14.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.65 | 29.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 711.42 | 29.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 710.69 | 29.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 717.52 | 28.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 353.75 | 58.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.99 ms | 2 | 346.42 | 59.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.30 ms | 3 | 329.04 | 63.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.24 ms | 3 | 332.48 | 62.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.43 ms | 3 | 322.27 | 64.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.30 | 64.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.47 ms | 3 | 320.51 | 64.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.18 ms | 2 | 335.71 | 61.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.59 ms | 3 | 314.50 | 65.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.53 ms | 3 | 317.68 | 65.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 480.61 | 43.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 487.00 | 42.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.68 | 43.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.25 | 42.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.35 ms | 2 | 476.73 | 43.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 479.72 | 43.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.58 | 43.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 482.10 | 43.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 469.92 | 44.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.70 | 43.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.42 | 56.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.66 ms | 2 | 366.21 | 56.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 819.13 | 25.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.72 | 24.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.21 | 48.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.62 | 50.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.82 | 57.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 973.47 | 21.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.60 | 48.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 829.89 | 24.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.66 | 41.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.11 | 41.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 497.97 | 41.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.15 ms | 2 | 499.41 | 41.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.60 | 43.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.20 | 44.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.33 | 44.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.45 | 44.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.92 | 44.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.20 | 44.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.19 | 67.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.73 ms | 3 | 308.14 | 67.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.47 | 68.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.73 ms | 3 | 308.26 | 67.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.20 | 69.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.54 ms | 3 | 316.84 | 65.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.54 ms | 3 | 275.07 | 75.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.54 | 77.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.77 ms | 3 | 266.75 | 77.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.79 ms | 3 | 266.29 | 77.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.95 | 48.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.72 | 48.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.77 | 48.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.22 | 48.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.67 | 47.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.31 | 48.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 387.02 | 53.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.27 | 53.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 396.87 | 52.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 383.22 | 54.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 56.62 us | 0 | 36621.81 | 566.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 59.92 us | 0 | 34603.25 | 599.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.11 | 40.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.77 | 35.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 533.79 | 38.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.88 | 35.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 535.01 | 38.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 576.89 | 35.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.53 | 39.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.76 | 35.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.40 | 40.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.44 | 38.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.98 | 41.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.42 | 38.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 52.93 us | 0 | 39177.75 | 529.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 56.28 us | 0 | 36843.04 | 562.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.93 ms | 1 | 527.76 | 39.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.82 | 36.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.00 | 38.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 581.87 | 35.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.17 | 39.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.96 | 35.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.07 | 39.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 575.12 | 36.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.68 | 42.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 541.76 | 38.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 501.23 | 41.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 540.75 | 38.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 56.15 us | 0 | 36929.65 | 561.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 54.11 us | 0 | 38322.65 | 541.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.18 ms | 2 | 335.44 | 61.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.63 | 51.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.64 | 60.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.14 | 49.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.83 | 62.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.84 | 49.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.68 | 61.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.14 | 49.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 6.01 ms | 2 | 345.01 | 60.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 410.18 | 50.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.92 ms | 2 | 350.12 | 59.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.73 | 50.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 54.50 us | 0 | 38049.80 | 544.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 51.76 us | 0 | 40065.69 | 517.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.23 | 57.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.46 | 49.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.14 | 56.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.91 | 49.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.65 ms | 2 | 366.77 | 56.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.25 | 50.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.58 ms | 2 | 371.29 | 55.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.66 | 49.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.54 ms | 2 | 374.48 | 55.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.55 | 50.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.66 ms | 2 | 366.48 | 56.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.92 | 50.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.97 | 49.37 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.51 | 50.27 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 908.88 us | 0 | 2281.48 | 9.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 889.71 us | 0 | 2330.66 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 903.72 us | 0 | 2294.53 | 9.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 903.86 us | 0 | 2294.17 | 9.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 798.97 us | 0 | 2595.35 | 7.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 794.10 us | 0 | 2611.27 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 797.35 us | 0 | 2600.61 | 7.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 807.38 us | 0 | 2568.30 | 8.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 899.34 us | 0 | 2305.69 | 8.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 861.97 us | 0 | 2405.64 | 8.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 825.09 us | 0 | 2513.17 | 8.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 848.96 us | 0 | 2442.51 | 8.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.50 | 34.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.54 | 34.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.57 | 35.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 586.74 | 35.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.74 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 588.03 | 35.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.10 | 35.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 593.11 | 34.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 579.07 | 35.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.69 | 35.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 592.42 | 35.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.63 | 34.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 87.34 us | 0 | 23740.61 | 873.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 99.24 us | 0 | 20894.38 | 992.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.14 | 20.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 984.47 | 21.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 876.62 | 23.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.31 | 23.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.26 | 24.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 853.17 | 24.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 852.48 | 24.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 867.87 | 23.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 708.31 us | 0 | 2927.55 | 7.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 719.68 us | 0 | 2881.26 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 713.79 us | 0 | 2905.06 | 7.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 722.04 us | 0 | 2871.86 | 7.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 727.07 us | 0 | 2851.98 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 734.91 us | 0 | 2821.57 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1152.94 | 17.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1156.12 | 17.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1148.97 | 18.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1126.68 | 18.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.46 | 23.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.31 | 23.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1773.95 | 11.69 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1832.99 | 11.31 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1781.91 | 11.64 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1801.03 | 11.51 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1836.93 | 11.29 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1800.36 | 11.52 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.24 ms | 2 | 395.83 | 52.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.69 | 51.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 399.06 | 51.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 398.05 | 52.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.27 | 73.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 281.11 | 73.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 908.70 | 22.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.64 | 23.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 925.07 | 22.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 925.60 | 22.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.64 | 26.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 770.35 | 26.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 695.27 us | 0 | 2982.43 | 6.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 721.55 us | 0 | 2873.82 | 7.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 695.46 us | 0 | 2981.65 | 6.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 717.58 us | 0 | 2889.72 | 7.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 675.94 us | 0 | 3067.73 | 6.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 669.59 us | 0 | 3096.83 | 6.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1547.52 | 13.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1552.18 | 13.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1548.46 | 13.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1548.35 | 13.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1454.20 | 14.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.52 ms | 0 | 1362.79 | 15.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 714.18 | 29.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.05 ms | 1 | 680.11 | 30.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.98 ms | 1 | 695.41 | 29.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.86 ms | 1 | 724.16 | 28.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.99 ms | 2 | 346.18 | 59.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.91 ms | 2 | 350.88 | 59.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.38 ms | 3 | 325.02 | 63.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.41 ms | 3 | 323.58 | 64.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.53 ms | 3 | 317.32 | 65.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.52 ms | 3 | 317.88 | 65.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.56 ms | 3 | 316.30 | 65.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.42 ms | 3 | 323.17 | 64.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.42 | 64.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.70 ms | 3 | 309.59 | 66.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 495.36 | 41.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 502.76 | 41.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 501.18 | 41.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.21 ms | 2 | 492.26 | 42.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 503.18 | 41.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 495.11 | 41.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 503.92 | 41.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.91 | 39.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.68 | 41.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.42 | 39.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.87 ms | 2 | 353.23 | 58.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.97 ms | 2 | 347.58 | 59.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 823.24 | 25.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 821.14 | 25.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.22 | 48.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.00 | 49.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.71 | 57.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 932.95 | 22.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 428.99 | 48.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 831.45 | 24.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.33 | 41.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.87 | 41.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.44 | 40.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.74 | 40.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.77 | 43.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.23 | 44.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.11 | 45.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.71 | 45.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.45 | 44.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.85 | 45.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.39 | 67.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.74 ms | 3 | 307.43 | 67.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.21 | 67.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.72 ms | 3 | 308.43 | 67.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.43 | 71.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.55 ms | 3 | 316.48 | 65.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.14 | 77.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 270.97 | 76.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.20 | 77.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.81 ms | 3 | 265.47 | 78.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.85 | 50.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.39 | 49.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.65 | 49.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.36 | 49.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.35 | 48.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.41 | 50.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.35 ms | 2 | 387.88 | 53.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.50 ms | 2 | 377.25 | 54.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 395.13 | 52.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.92 | 54.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 54.92 us | 0 | 37756.74 | 549.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 54.13 us | 0 | 38310.61 | 541.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.55 | 39.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.40 | 35.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.32 | 39.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.50 | 35.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.22 | 38.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.21 | 35.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.59 | 38.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.32 | 35.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.82 | 40.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 533.76 | 38.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 480.86 | 43.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.55 | 38.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 86.95 us | 0 | 23847.64 | 869.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 63.32 us | 0 | 32748.46 | 633.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 526.74 | 39.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.74 | 35.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.67 | 39.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 580.63 | 35.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 533.81 | 38.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.18 | 35.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.93 | 39.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.60 | 35.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 496.37 | 41.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.36 | 38.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.15 ms | 2 | 499.73 | 41.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 521.87 | 39.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 56.94 us | 0 | 36420.48 | 569.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 52.56 us | 0 | 39453.56 | 525.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.12 ms | 2 | 338.83 | 61.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 420.16 | 49.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.05 ms | 2 | 342.49 | 60.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.66 | 49.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.66 | 61.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.00 ms | 2 | 414.95 | 49.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.15 ms | 2 | 337.21 | 61.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.97 | 49.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 6.07 ms | 2 | 341.57 | 60.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.34 | 51.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.91 ms | 2 | 350.98 | 59.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.17 ms | 2 | 400.87 | 51.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 63.27 us | 0 | 32772.27 | 632.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 59.92 us | 0 | 34605.56 | 599.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.67 ms | 2 | 366.00 | 56.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.16 | 49.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.12 | 56.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.30 | 49.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.60 | 55.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 414.04 | 50.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.34 | 57.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 413.61 | 50.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 378.80 | 54.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 409.01 | 50.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.40 | 55.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 408.62 | 50.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 413.67 | 50.13 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.87 | 49.39 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 878.43 us | 0 | 2360.56 | 8.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 905.40 us | 0 | 2290.27 | 9.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 913.49 us | 0 | 2269.98 | 9.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 883.45 us | 0 | 2347.16 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 788.28 us | 0 | 2630.54 | 7.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 814.24 us | 0 | 2546.66 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 815.85 us | 0 | 2541.65 | 8.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 788.68 us | 0 | 2629.19 | 7.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 860.53 us | 0 | 2409.69 | 8.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 881.88 us | 0 | 2351.34 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 816.02 us | 0 | 2541.13 | 8.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 825.72 us | 0 | 2511.26 | 8.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.41 | 34.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.42 | 34.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.45 | 35.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.81 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 592.99 | 34.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 594.10 | 34.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.87 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.42 | 34.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.35 | 34.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.93 | 34.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.26 | 34.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.70 ms | 1 | 559.75 | 37.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 79.86 us | 0 | 25965.44 | 798.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 74.59 us | 0 | 27799.60 | 745.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.14 ms | 1 | 967.13 | 21.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.93 | 20.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.72 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 872.02 | 23.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 852.23 | 24.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 857.76 | 24.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 857.22 | 24.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 868.39 | 23.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 714.41 us | 0 | 2902.53 | 7.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 720.29 us | 0 | 2878.82 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 717.47 us | 0 | 2890.17 | 7.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 715.81 us | 0 | 2896.86 | 7.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 722.75 us | 0 | 2869.05 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 719.75 us | 0 | 2881.02 | 7.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1087.36 | 19.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.69 | 19.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.83 | 19.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.23 | 19.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.51 ms | 1 | 825.28 | 25.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.51 ms | 1 | 825.04 | 25.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1647.73 | 12.58 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1683.32 | 12.32 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1683.56 | 12.32 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1682.34 | 12.33 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.25 ms | 0 | 1656.73 | 12.52 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.22 ms | 0 | 1693.01 | 12.25 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.37 | 52.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.41 | 53.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.28 | 53.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 395.28 | 52.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.86 | 72.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.38 | 73.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 884.16 | 23.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 876.32 | 23.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.92 | 23.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.32 ms | 1 | 894.27 | 23.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 756.78 | 27.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 755.61 | 27.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 691.23 us | 0 | 2999.89 | 6.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 671.91 us | 0 | 3086.15 | 6.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 686.20 us | 0 | 3021.86 | 6.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 664.62 us | 0 | 3119.97 | 6.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 665.90 us | 0 | 3114.00 | 6.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 682.16 us | 0 | 3039.76 | 6.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.36 ms | 0 | 1525.34 | 13.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1546.94 | 13.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1553.53 | 13.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1552.96 | 13.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1449.24 | 14.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1454.46 | 14.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.98 ms | 1 | 696.25 | 29.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.70 | 29.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.90 ms | 1 | 713.82 | 29.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 672.50 | 30.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 332.69 | 62.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.57 | 62.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.44 | 66.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.54 ms | 3 | 317.01 | 65.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.44 | 64.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.53 ms | 3 | 317.53 | 65.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.55 ms | 3 | 316.56 | 65.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.54 ms | 3 | 316.96 | 65.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.12 | 66.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.61 | 68.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.76 | 49.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.98 | 48.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.63 ms | 2 | 448.16 | 46.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.72 | 45.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.79 | 45.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.31 | 45.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.13 | 45.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 451.02 | 45.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.17 | 44.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.55 ms | 2 | 455.70 | 45.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.71 | 57.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.65 | 57.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.57 ms | 1 | 807.81 | 25.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.41 | 24.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.87 | 49.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.49 | 48.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.96 ms | 2 | 348.15 | 59.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 972.50 | 21.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.20 | 49.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.51 ms | 1 | 826.69 | 25.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 496.22 | 41.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 487.26 | 42.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.24 ms | 2 | 488.60 | 42.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.55 | 41.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 477.59 | 43.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.55 | 45.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.73 | 44.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 454.26 | 45.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 459.69 | 45.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 465.44 | 44.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.73 ms | 3 | 307.97 | 67.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.74 ms | 3 | 307.64 | 67.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.79 ms | 3 | 305.45 | 67.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.93 | 68.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.80 | 71.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.63 ms | 3 | 312.92 | 66.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.49 | 75.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.69 ms | 3 | 269.79 | 76.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 9.05 ms | 4 | 229.11 | 90.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.77 ms | 3 | 266.99 | 77.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.19 | 49.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.05 | 48.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 433.15 | 47.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.75 ms | 2 | 436.95 | 47.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 433.45 | 47.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 434.18 | 47.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 395.17 | 52.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.45 ms | 2 | 380.36 | 54.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.37 | 52.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 379.05 | 54.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 54.58 us | 0 | 37989.85 | 545.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 68.66 us | 0 | 30202.75 | 686.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.83 | 38.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 583.98 | 35.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 536.30 | 38.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.61 | 35.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.33 | 38.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.60 ms | 1 | 576.25 | 35.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.17 | 38.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 582.10 | 35.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 501.69 | 41.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.93 | 38.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.47 | 42.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 533.94 | 38.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 57.92 us | 0 | 35798.01 | 579.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 55.42 us | 0 | 37412.72 | 554.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.55 | 38.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.67 ms | 1 | 565.14 | 36.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.10 | 39.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.30 | 35.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.49 | 38.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 573.96 | 36.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.89 | 40.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.14 | 35.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.85 | 41.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.76 | 38.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.06 | 40.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.75 | 38.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 58.49 us | 0 | 35452.82 | 584.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 50.82 us | 0 | 40802.03 | 508.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 6.07 ms | 2 | 341.43 | 60.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 5.04 ms | 2 | 411.54 | 50.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 6.09 ms | 2 | 340.33 | 60.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 411.89 | 50.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.23 | 62.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.02 ms | 2 | 412.93 | 50.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.52 | 62.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 5.02 ms | 2 | 412.73 | 50.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.93 ms | 2 | 349.61 | 59.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.37 | 50.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.92 ms | 2 | 350.47 | 59.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.69 | 50.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 54.65 us | 0 | 37943.97 | 546.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 58.30 us | 0 | 35568.36 | 583.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 5.58 ms | 2 | 371.28 | 55.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 419.14 | 49.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 5.62 ms | 2 | 369.18 | 56.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.23 | 49.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 5.59 ms | 2 | 371.17 | 55.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.95 | 49.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.70 ms | 2 | 363.49 | 57.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 412.18 | 50.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.59 ms | 2 | 370.64 | 55.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.17 | 50.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.69 ms | 2 | 364.12 | 56.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.41 | 51.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.45 | 48.40 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.37 | 48.63 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
