# Eidos color Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 20 | 893.24 us | 0 | 2321.43 | 17.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 20 | 888.74 us | 0 | 2333.20 | 17.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 20 | 888.39 us | 0 | 2334.12 | 17.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 20 | 875.48 us | 0 | 2368.54 | 17.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 20 | 790.21 us | 0 | 2624.13 | 15.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 20 | 819.12 us | 0 | 2531.49 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 20 | 790.38 us | 0 | 2623.55 | 15.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 20 | 835.46 us | 0 | 2481.98 | 16.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 20 | 872.48 us | 0 | 2376.68 | 17.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 20 | 864.14 us | 0 | 2399.60 | 17.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 20 | 825.05 us | 0 | 2513.31 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 20 | 851.24 us | 0 | 2435.98 | 17.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.51 ms | 1 | 591.51 | 70.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 587.29 | 70.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 20 | 3.50 ms | 1 | 592.95 | 69.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 20 | 3.51 ms | 1 | 590.43 | 70.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 20 | 3.65 ms | 1 | 568.32 | 72.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 588.19 | 70.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.54 ms | 1 | 586.32 | 70.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 586.89 | 70.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 587.91 | 70.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 20 | 3.58 ms | 1 | 578.54 | 71.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 20 | 3.56 ms | 1 | 583.24 | 71.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 20 | 3.60 ms | 1 | 575.27 | 72.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 81.32 us | 0 | 25500.52 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 77.70 us | 0 | 26687.60 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.15 ms | 1 | 962.54 | 43.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.07 ms | 0 | 1002.18 | 41.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.40 ms | 1 | 864.02 | 48.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.38 ms | 1 | 872.38 | 47.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.55 ms | 1 | 812.90 | 51.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.54 ms | 1 | 817.24 | 50.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.51 ms | 1 | 825.69 | 50.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.78 ms | 1 | 745.64 | 55.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 766.74 us | 0 | 2704.43 | 15.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 753.68 us | 0 | 2751.30 | 15.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 721.46 us | 0 | 2874.19 | 14.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 718.35 us | 0 | 2886.60 | 14.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 725.08 us | 0 | 2859.84 | 14.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 744.92 us | 0 | 2783.65 | 14.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.99 ms | 0 | 1042.35 | 39.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.96 ms | 0 | 1058.67 | 39.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.96 ms | 0 | 1059.14 | 39.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 1.95 ms | 0 | 1064.93 | 38.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.33 ms | 1 | 889.48 | 46.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.27 ms | 1 | 911.96 | 45.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.42 ms | 0 | 1459.57 | 28.41 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.44 ms | 0 | 1438.01 | 28.84 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.41 ms | 0 | 1469.90 | 28.21 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 1.42 ms | 0 | 1460.94 | 28.39 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 1.43 ms | 0 | 1453.08 | 28.54 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 1.42 ms | 0 | 1462.18 | 28.36 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.25 ms | 2 | 395.30 | 104.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.25 ms | 2 | 394.92 | 105.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.19 ms | 2 | 399.28 | 103.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 5.27 ms | 2 | 393.47 | 105.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.56 ms | 3 | 274.15 | 151.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.51 ms | 3 | 276.19 | 150.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.26 ms | 1 | 916.15 | 45.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.25 ms | 1 | 922.27 | 44.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.25 ms | 1 | 923.35 | 44.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.26 ms | 1 | 917.18 | 45.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.24 ms | 1 | 640.89 | 64.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.80 ms | 1 | 741.89 | 55.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 932.46 us | 0 | 2223.79 | 18.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 926.42 us | 0 | 2238.28 | 18.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 929.65 us | 0 | 2230.51 | 18.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 958.38 us | 0 | 2163.66 | 19.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 925.46 us | 0 | 2240.62 | 18.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 956.83 us | 0 | 2167.15 | 19.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.42 ms | 0 | 1461.44 | 28.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.36 ms | 0 | 1528.82 | 27.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.37 ms | 0 | 1517.84 | 27.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.35 ms | 0 | 1534.67 | 27.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 20 | 1.45 ms | 0 | 1429.95 | 29.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 20 | 1.41 ms | 0 | 1467.46 | 28.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.16 ms | 1 | 656.48 | 63.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 3.17 ms | 1 | 654.01 | 63.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.25 ms | 1 | 637.39 | 65.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 3.29 ms | 1 | 631.18 | 65.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 7.40 ms | 3 | 280.32 | 147.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 7.21 ms | 3 | 287.63 | 144.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 7.36 ms | 3 | 281.83 | 147.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 7.42 ms | 3 | 279.56 | 148.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.51 ms | 3 | 276.22 | 150.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.28 ms | 3 | 284.69 | 145.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 7.59 ms | 3 | 273.10 | 151.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 8.80 ms | 4 | 235.66 | 175.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.73 ms | 3 | 268.26 | 154.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 7.79 ms | 3 | 266.03 | 155.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 6.98 ms | 3 | 297.26 | 139.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 6.98 ms | 3 | 297.25 | 139.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 6.84 ms | 3 | 302.94 | 136.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 6.76 ms | 3 | 306.93 | 135.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 5.50 ms | 2 | 376.99 | 110.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 5.58 ms | 2 | 371.54 | 111.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 6.49 ms | 3 | 319.56 | 129.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 5.33 ms | 2 | 388.92 | 106.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 6.48 ms | 3 | 319.98 | 129.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 5.96 ms | 2 | 347.91 | 119.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.31 ms | 2 | 390.51 | 106.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.39 ms | 2 | 384.90 | 107.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.50 ms | 1 | 829.02 | 50.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.56 ms | 1 | 810.57 | 51.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.06 | 96.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 5.55 ms | 2 | 373.71 | 110.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.93 ms | 2 | 349.82 | 118.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 2.13 ms | 1 | 971.55 | 42.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 5.82 ms | 2 | 356.50 | 116.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 2.54 ms | 1 | 815.55 | 50.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 4.63 ms | 2 | 447.46 | 92.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 4.62 ms | 2 | 448.41 | 92.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 4.56 ms | 2 | 455.08 | 91.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 4.66 ms | 2 | 444.51 | 93.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.76 ms | 2 | 435.21 | 95.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.93 ms | 2 | 420.74 | 98.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 4.94 ms | 2 | 419.60 | 98.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 4.80 ms | 2 | 431.95 | 96.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 4.87 ms | 2 | 425.78 | 97.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 4.91 ms | 2 | 422.03 | 98.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 8.77 ms | 4 | 236.33 | 175.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 8.74 ms | 4 | 237.31 | 174.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 8.54 ms | 4 | 242.86 | 170.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 8.54 ms | 4 | 242.75 | 170.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 9.03 ms | 4 | 229.62 | 180.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 8.24 ms | 3 | 251.54 | 164.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 7.93 ms | 3 | 261.59 | 158.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 7.71 ms | 3 | 269.01 | 154.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.97 ms | 3 | 260.33 | 159.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 7.89 ms | 3 | 262.84 | 157.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 7.73 ms | 3 | 268.21 | 154.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 7.77 ms | 3 | 266.90 | 155.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 7.90 ms | 3 | 262.32 | 158.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 7.81 ms | 3 | 265.47 | 156.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.17 ms | 3 | 289.07 | 143.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.13 ms | 3 | 290.63 | 142.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 7.37 ms | 3 | 281.22 | 147.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 7.16 ms | 3 | 289.71 | 143.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.80 ms | 3 | 265.95 | 155.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 7.71 ms | 3 | 268.99 | 154.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 20 | 60.50 us | 0 | 34273.25 | 1.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 20 | 65.19 us | 0 | 31808.56 | 1.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 4.79 ms | 2 | 432.56 | 95.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 4.17 ms | 2 | 496.72 | 83.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.63 | 96.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.14 ms | 1 | 500.31 | 82.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.71 ms | 2 | 439.98 | 94.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 499.02 | 83.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.72 ms | 2 | 438.89 | 94.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.10 ms | 1 | 506.09 | 81.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 4.98 ms | 2 | 416.10 | 99.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 4.32 ms | 2 | 480.45 | 86.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 4.92 ms | 2 | 421.41 | 98.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 4.56 ms | 2 | 454.86 | 91.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 20 | 53.91 us | 0 | 38466.96 | 1.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 20 | 50.11 us | 0 | 41379.31 | 1.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.71 ms | 2 | 439.84 | 94.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.14 ms | 1 | 500.76 | 82.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.67 ms | 2 | 444.37 | 93.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.10 ms | 1 | 506.02 | 81.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 4.79 ms | 2 | 433.09 | 95.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 4.12 ms | 1 | 502.99 | 82.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.42 | 96.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.14 ms | 1 | 501.12 | 82.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 5.10 ms | 2 | 406.73 | 101.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 5.18 ms | 2 | 400.16 | 103.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 5.06 ms | 2 | 409.48 | 101.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 4.33 ms | 2 | 478.44 | 86.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 20 | 50.21 us | 0 | 41301.01 | 1.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 20 | 58.78 us | 0 | 35279.71 | 1.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 5.05 ms | 2 | 410.45 | 101.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 4.45 ms | 2 | 465.66 | 89.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 5.05 ms | 2 | 410.75 | 100.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.48 ms | 2 | 462.44 | 89.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.82 ms | 2 | 430.10 | 96.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.24 ms | 2 | 488.64 | 84.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.44 | 96.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.26 ms | 2 | 487.19 | 85.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 5.21 ms | 2 | 398.11 | 104.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.17 | 96.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.46 ms | 2 | 379.46 | 109.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.39 ms | 2 | 385.02 | 107.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 20 | 54.22 us | 0 | 38247.72 | 1.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 20 | 52.23 us | 0 | 39705.12 | 1.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.88 ms | 2 | 425.02 | 97.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.26 ms | 2 | 486.43 | 85.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.82 ms | 2 | 430.64 | 96.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.20 ms | 2 | 494.13 | 83.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.76 ms | 2 | 436.00 | 95.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.40 ms | 2 | 471.42 | 87.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.79 ms | 2 | 433.00 | 95.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.52 ms | 2 | 459.23 | 90.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 5.92 ms | 2 | 350.12 | 118.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 5.16 ms | 2 | 401.55 | 103.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 5.64 ms | 2 | 367.47 | 112.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 5.12 ms | 2 | 405.02 | 102.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 20 | 4.91 ms | 2 | 422.46 | 98.17 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 20 | 5.02 ms | 2 | 412.80 | 100.46 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 20 | 888.26 us | 0 | 2334.45 | 17.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 20 | 915.64 us | 0 | 2264.65 | 18.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 20 | 916.67 us | 0 | 2262.11 | 18.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 20 | 880.30 us | 0 | 2355.55 | 17.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 20 | 804.77 us | 0 | 2576.64 | 16.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 20 | 816.38 us | 0 | 2539.99 | 16.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 20 | 820.59 us | 0 | 2526.98 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 20 | 824.48 us | 0 | 2515.06 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 20 | 851.54 us | 0 | 2435.11 | 17.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 20 | 888.96 us | 0 | 2332.60 | 17.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 20 | 857.61 us | 0 | 2417.89 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 20 | 835.61 us | 0 | 2481.54 | 16.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.52 ms | 1 | 588.63 | 70.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.61 ms | 1 | 574.54 | 72.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 20 | 3.52 ms | 1 | 588.29 | 70.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 20 | 3.96 ms | 1 | 523.49 | 79.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 20 | 3.51 ms | 1 | 591.23 | 70.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 20 | 3.46 ms | 1 | 599.88 | 69.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 588.01 | 70.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.47 ms | 1 | 596.84 | 69.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 20 | 3.58 ms | 1 | 578.78 | 71.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 20 | 3.60 ms | 1 | 575.69 | 72.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 20 | 3.58 ms | 1 | 578.68 | 71.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 20 | 3.59 ms | 1 | 577.92 | 71.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 88.61 us | 0 | 23400.10 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 78.45 us | 0 | 26431.45 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.05 ms | 0 | 1011.96 | 40.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.07 ms | 1 | 999.82 | 41.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.40 ms | 1 | 865.35 | 47.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.46 ms | 1 | 842.21 | 49.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.47 ms | 1 | 838.90 | 49.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.43 ms | 1 | 853.91 | 48.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.39 ms | 1 | 866.59 | 47.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.45 ms | 1 | 845.26 | 49.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 743.18 us | 0 | 2790.16 | 14.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 723.78 us | 0 | 2864.97 | 14.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 734.31 us | 0 | 2823.89 | 14.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 713.81 us | 0 | 2904.97 | 14.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 725.81 us | 0 | 2856.95 | 14.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 733.20 us | 0 | 2828.16 | 14.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.98 ms | 0 | 1048.91 | 39.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.02 ms | 0 | 1028.17 | 40.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.99 ms | 0 | 1041.34 | 39.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.00 ms | 0 | 1037.89 | 39.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.31 ms | 1 | 897.22 | 46.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.30 ms | 1 | 902.95 | 45.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.53 ms | 0 | 1355.59 | 30.59 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.60 ms | 0 | 1298.44 | 31.94 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.54 ms | 0 | 1342.35 | 30.90 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 1.53 ms | 0 | 1357.92 | 30.54 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 1.60 ms | 0 | 1295.79 | 32.01 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 1.57 ms | 0 | 1324.87 | 31.30 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.28 ms | 2 | 392.86 | 105.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.27 ms | 2 | 393.20 | 105.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.29 ms | 2 | 391.93 | 105.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 5.25 ms | 2 | 395.26 | 104.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.49 ms | 3 | 276.68 | 149.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.50 ms | 3 | 276.66 | 149.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.26 ms | 1 | 917.87 | 45.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.28 ms | 1 | 909.24 | 45.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.26 ms | 1 | 917.81 | 45.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.26 ms | 1 | 917.31 | 45.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.64 ms | 1 | 569.82 | 72.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.77 ms | 1 | 747.96 | 55.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 934.98 us | 0 | 2217.81 | 18.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 958.04 us | 0 | 2164.42 | 19.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 932.20 us | 0 | 2224.42 | 18.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 925.84 us | 0 | 2239.70 | 18.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 946.58 us | 0 | 2190.62 | 18.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 922.30 us | 0 | 2248.30 | 18.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.36 ms | 0 | 1524.81 | 27.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.38 ms | 0 | 1499.79 | 27.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.34 ms | 0 | 1544.72 | 26.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.37 ms | 0 | 1514.68 | 27.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 20 | 1.41 ms | 0 | 1467.73 | 28.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 20 | 1.44 ms | 0 | 1442.31 | 28.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.13 ms | 1 | 663.29 | 62.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 3.14 ms | 1 | 661.15 | 62.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.17 ms | 1 | 654.76 | 63.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 3.13 ms | 1 | 663.27 | 62.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 15.43 ms | 7 | 134.39 | 308.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 15.12 ms | 7 | 137.16 | 302.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 15.06 ms | 7 | 137.70 | 301.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 16.01 ms | 7 | 129.51 | 320.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 14.30 ms | 6 | 144.99 | 286.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 14.94 ms | 7 | 138.78 | 298.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 14.69 ms | 7 | 141.17 | 293.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 16.41 ms | 7 | 126.39 | 328.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 15.23 ms | 7 | 136.11 | 304.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 16.53 ms | 7 | 125.43 | 330.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 14.63 ms | 7 | 141.76 | 292.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 14.59 ms | 7 | 142.12 | 291.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 15.49 ms | 7 | 133.90 | 309.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 15.23 ms | 7 | 136.14 | 304.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 14.83 ms | 7 | 139.78 | 296.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 14.78 ms | 7 | 140.30 | 295.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 15.63 ms | 7 | 132.68 | 312.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 15.11 ms | 7 | 137.20 | 302.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 14.47 ms | 6 | 143.30 | 289.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 15.39 ms | 7 | 134.76 | 307.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.53 ms | 2 | 375.10 | 110.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.31 ms | 2 | 390.23 | 106.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.49 ms | 1 | 832.49 | 49.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.54 ms | 1 | 817.00 | 50.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.15 | 96.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.00 | 96.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.84 ms | 2 | 354.87 | 116.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 2.21 ms | 1 | 939.13 | 44.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 5.67 ms | 2 | 365.62 | 113.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 2.43 ms | 1 | 852.58 | 48.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 12.41 ms | 5 | 167.11 | 248.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 12.70 ms | 6 | 163.29 | 253.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 12.68 ms | 6 | 163.58 | 253.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 12.49 ms | 6 | 166.06 | 249.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 12.49 ms | 6 | 166.01 | 249.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 12.60 ms | 6 | 164.51 | 252.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 12.33 ms | 5 | 168.19 | 246.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 12.54 ms | 6 | 165.36 | 250.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 12.29 ms | 5 | 168.77 | 245.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 12.32 ms | 5 | 168.36 | 246.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 9.22 ms | 4 | 224.95 | 184.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 9.08 ms | 4 | 228.40 | 181.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 9.14 ms | 4 | 226.95 | 182.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 8.96 ms | 4 | 231.44 | 179.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 9.42 ms | 4 | 220.11 | 188.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 8.86 ms | 4 | 234.16 | 177.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 8.45 ms | 4 | 245.49 | 168.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 8.84 ms | 4 | 234.51 | 176.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 8.57 ms | 4 | 241.84 | 171.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 8.69 ms | 4 | 238.55 | 173.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 24.94 ms | 12 | 83.14 | 498.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 24.74 ms | 11 | 83.82 | 494.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 24.40 ms | 11 | 84.98 | 488.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 24.37 ms | 11 | 85.09 | 487.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 24.77 ms | 11 | 83.70 | 495.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 25.21 ms | 12 | 82.26 | 504.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 24.52 ms | 11 | 84.57 | 490.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 25.57 ms | 12 | 81.10 | 511.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 24.55 ms | 11 | 84.48 | 490.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 24.36 ms | 11 | 85.13 | 487.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 20 | 48.03 us | 0 | 43174.81 | 960.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 20 | 52.80 us | 0 | 39269.01 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 4.77 ms | 2 | 435.11 | 95.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.66 | 83.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.23 | 96.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.30 ms | 2 | 481.81 | 86.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.71 ms | 2 | 440.63 | 94.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.24 ms | 2 | 488.68 | 84.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.69 ms | 2 | 441.67 | 93.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.09 ms | 1 | 506.52 | 81.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 4.99 ms | 2 | 415.69 | 99.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 4.36 ms | 2 | 475.96 | 87.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 5.02 ms | 2 | 412.96 | 100.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 4.53 ms | 2 | 457.71 | 90.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 20 | 52.20 us | 0 | 39727.18 | 1.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 20 | 51.57 us | 0 | 40208.64 | 1.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.75 ms | 2 | 436.49 | 95.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.13 ms | 1 | 502.32 | 82.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.70 ms | 2 | 440.99 | 94.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.13 ms | 1 | 502.14 | 82.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 5.17 ms | 2 | 400.75 | 103.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 4.23 ms | 2 | 490.43 | 84.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.41 | 96.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.12 ms | 1 | 503.18 | 82.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 4.99 ms | 2 | 415.71 | 99.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 4.56 ms | 2 | 454.94 | 91.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 5.05 ms | 2 | 410.35 | 101.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 4.33 ms | 2 | 478.51 | 86.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 20 | 55.24 us | 0 | 37534.62 | 1.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 20 | 68.28 us | 0 | 30371.29 | 1.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 5.05 ms | 2 | 410.79 | 100.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 4.44 ms | 2 | 467.40 | 88.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.99 ms | 2 | 415.45 | 99.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.44 ms | 2 | 467.20 | 88.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.17 | 96.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.33 ms | 2 | 478.93 | 86.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.81 ms | 2 | 431.21 | 96.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.19 ms | 2 | 494.95 | 83.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 5.20 ms | 2 | 398.76 | 104.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 4.78 ms | 2 | 433.78 | 95.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.38 ms | 2 | 385.54 | 107.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.25 ms | 2 | 394.89 | 105.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 20 | 68.96 us | 0 | 30068.73 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 20 | 59.06 us | 0 | 35111.84 | 1.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.18 | 96.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.33 ms | 2 | 478.78 | 86.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.82 ms | 2 | 430.31 | 96.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.24 ms | 2 | 489.26 | 84.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.77 ms | 2 | 434.45 | 95.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.44 ms | 2 | 466.59 | 88.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.82 ms | 2 | 429.83 | 96.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.55 ms | 2 | 456.21 | 90.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 5.32 ms | 2 | 390.14 | 106.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 4.84 ms | 2 | 428.65 | 96.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 5.43 ms | 2 | 382.09 | 108.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 4.96 ms | 2 | 417.79 | 99.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 20 | 4.95 ms | 2 | 418.57 | 99.08 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 20 | 5.00 ms | 2 | 414.90 | 99.96 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 20 | 891.33 us | 0 | 2326.40 | 17.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 20 | 884.03 us | 0 | 2345.63 | 17.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 20 | 886.55 us | 0 | 2338.96 | 17.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 20 | 891.77 us | 0 | 2325.27 | 17.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 20 | 793.42 us | 0 | 2613.49 | 15.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 20 | 788.98 us | 0 | 2628.21 | 15.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 20 | 798.35 us | 0 | 2597.35 | 15.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 20 | 795.02 us | 0 | 2608.24 | 15.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 20 | 893.92 us | 0 | 2319.66 | 17.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 20 | 871.92 us | 0 | 2378.19 | 17.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 20 | 821.73 us | 0 | 2523.47 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 20 | 837.68 us | 0 | 2475.40 | 16.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.49 ms | 1 | 594.90 | 69.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.49 ms | 1 | 594.97 | 69.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 20 | 4.39 ms | 2 | 472.40 | 87.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 20 | 3.55 ms | 1 | 584.59 | 70.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 20 | 3.54 ms | 1 | 585.78 | 70.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 20 | 3.50 ms | 1 | 592.26 | 70.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 20 | 3.47 ms | 1 | 597.44 | 69.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 20 | 3.50 ms | 1 | 592.95 | 69.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 20 | 3.45 ms | 1 | 600.53 | 69.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 20 | 3.47 ms | 1 | 597.42 | 69.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 20 | 3.53 ms | 1 | 587.01 | 70.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 20 | 3.50 ms | 1 | 592.32 | 70.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 83.92 us | 0 | 24707.77 | 1.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 79.19 us | 0 | 26186.78 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.11 ms | 1 | 984.95 | 42.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 20 | 2.06 ms | 0 | 1007.48 | 41.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.38 ms | 1 | 869.73 | 47.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.41 ms | 1 | 858.78 | 48.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.50 ms | 1 | 828.52 | 50.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.46 ms | 1 | 844.25 | 49.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.45 ms | 1 | 845.73 | 49.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.43 ms | 1 | 854.00 | 48.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 711.91 us | 0 | 2912.74 | 14.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 722.83 us | 0 | 2868.74 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 714.18 us | 0 | 2903.45 | 14.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 739.60 us | 0 | 2803.68 | 14.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 721.70 us | 0 | 2873.21 | 14.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 747.81 us | 0 | 2772.90 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.96 ms | 0 | 1059.17 | 39.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.95 ms | 0 | 1063.67 | 38.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.92 ms | 0 | 1078.74 | 38.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.08 ms | 1 | 994.92 | 41.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.43 ms | 1 | 852.45 | 48.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.39 ms | 1 | 868.03 | 47.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 1.49 ms | 0 | 1390.24 | 29.83 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.44 ms | 0 | 1438.51 | 28.83 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.48 ms | 0 | 1404.23 | 29.53 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 1.44 ms | 0 | 1437.46 | 28.85 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 1.43 ms | 0 | 1447.96 | 28.64 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 1.47 ms | 0 | 1410.75 | 29.40 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.29 ms | 2 | 391.90 | 105.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.28 ms | 2 | 392.41 | 105.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.30 ms | 2 | 391.18 | 106.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 5.19 ms | 2 | 399.43 | 103.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 7.38 ms | 3 | 280.93 | 147.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 7.47 ms | 3 | 277.70 | 149.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 2.32 ms | 1 | 892.92 | 46.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 2.37 ms | 1 | 873.40 | 47.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.33 ms | 1 | 890.85 | 46.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.36 ms | 1 | 879.17 | 47.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.78 ms | 1 | 746.88 | 55.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.77 ms | 1 | 747.38 | 55.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 894.93 us | 0 | 2317.05 | 17.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 915.30 us | 0 | 2265.48 | 18.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 910.83 us | 0 | 2276.60 | 18.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 896.64 us | 0 | 2312.64 | 17.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 914.41 us | 0 | 2267.69 | 18.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 886.71 us | 0 | 2338.53 | 17.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.34 ms | 0 | 1550.68 | 26.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 20 | 1.36 ms | 0 | 1525.03 | 27.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.34 ms | 0 | 1545.56 | 26.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 20 | 1.34 ms | 0 | 1551.92 | 26.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 20 | 1.46 ms | 0 | 1421.98 | 29.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 20 | 1.44 ms | 0 | 1438.55 | 28.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.96 ms | 1 | 700.95 | 59.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.90 ms | 1 | 715.22 | 57.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 2.99 ms | 1 | 693.71 | 59.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 2.96 ms | 1 | 700.32 | 59.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 6.46 ms | 3 | 321.19 | 129.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 6.41 ms | 3 | 323.49 | 128.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 6.80 ms | 3 | 304.89 | 136.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 6.66 ms | 3 | 311.40 | 133.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 6.61 ms | 3 | 313.52 | 132.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 6.59 ms | 3 | 314.57 | 131.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 6.65 ms | 3 | 311.95 | 132.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 6.39 ms | 3 | 324.74 | 127.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.86 ms | 3 | 263.75 | 157.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 6.88 ms | 3 | 301.48 | 137.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 4.61 ms | 2 | 449.80 | 92.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 4.59 ms | 2 | 451.80 | 91.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.15 ms | 2 | 403.02 | 102.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 4.92 ms | 2 | 421.26 | 98.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.57 ms | 2 | 453.42 | 91.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.74 ms | 2 | 437.23 | 94.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 4.11 ms | 1 | 504.59 | 82.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 5.00 ms | 2 | 414.31 | 100.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 4.30 ms | 2 | 482.47 | 85.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 4.63 ms | 2 | 447.54 | 92.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.39 ms | 2 | 384.63 | 107.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.34 ms | 2 | 388.18 | 106.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 2.52 ms | 1 | 823.74 | 50.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 2.64 ms | 1 | 786.08 | 52.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 5.10 ms | 2 | 406.84 | 101.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.90 ms | 2 | 422.95 | 98.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.73 ms | 2 | 361.69 | 114.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 2.57 ms | 1 | 806.44 | 51.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 5.89 ms | 2 | 352.13 | 117.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 2.51 ms | 1 | 827.61 | 50.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.44 | 83.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 4.30 ms | 2 | 481.67 | 86.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.14 | 83.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.34 | 83.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 4.39 ms | 2 | 472.53 | 87.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 4.45 ms | 2 | 466.00 | 89.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 4.47 ms | 2 | 463.70 | 89.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 4.37 ms | 2 | 474.10 | 87.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 4.46 ms | 2 | 465.15 | 89.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 4.60 ms | 2 | 451.27 | 91.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 8.26 ms | 3 | 251.01 | 165.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 8.21 ms | 3 | 252.55 | 164.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 8.35 ms | 4 | 248.28 | 167.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 8.29 ms | 3 | 250.24 | 165.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 8.17 ms | 3 | 253.91 | 163.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 8.58 ms | 4 | 241.59 | 171.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 7.83 ms | 3 | 264.82 | 156.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 7.86 ms | 3 | 263.92 | 157.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 7.79 ms | 3 | 266.33 | 155.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 7.87 ms | 3 | 263.55 | 157.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 5.52 ms | 2 | 375.47 | 110.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 5.58 ms | 2 | 371.93 | 111.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 5.46 ms | 2 | 379.65 | 109.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 5.57 ms | 2 | 372.29 | 111.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 5.69 ms | 2 | 364.56 | 113.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 5.47 ms | 2 | 379.30 | 109.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 20 | 5.37 ms | 2 | 386.14 | 107.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 20 | 5.38 ms | 2 | 385.18 | 107.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 20 | 5.24 ms | 2 | 395.90 | 104.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 20 | 5.51 ms | 2 | 376.43 | 110.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 20 | 55.17 us | 0 | 37582.24 | 1.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 20 | 48.17 us | 0 | 43051.11 | 963.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 5.47 ms | 2 | 378.99 | 109.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 20 | 4.22 ms | 2 | 491.37 | 84.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.75 ms | 2 | 436.43 | 95.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.09 | 83.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.75 ms | 2 | 436.19 | 95.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 20 | 4.16 ms | 2 | 498.82 | 83.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.70 ms | 2 | 441.47 | 93.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 20 | 4.09 ms | 1 | 506.80 | 81.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 5.06 ms | 2 | 410.05 | 101.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 20 | 4.42 ms | 2 | 468.76 | 88.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 5.00 ms | 2 | 415.03 | 99.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 20 | 4.52 ms | 2 | 458.34 | 90.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 20 | 49.35 us | 0 | 42013.98 | 987.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 20 | 54.27 us | 0 | 38208.25 | 1.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.78 ms | 2 | 433.63 | 95.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 20 | 4.14 ms | 1 | 500.76 | 82.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.67 ms | 2 | 443.59 | 93.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 20 | 4.08 ms | 1 | 507.81 | 81.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 4.78 ms | 2 | 434.16 | 95.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 20 | 4.13 ms | 1 | 502.34 | 82.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.81 ms | 2 | 430.68 | 96.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 20 | 4.09 ms | 1 | 506.77 | 81.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 4.96 ms | 2 | 417.89 | 99.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 20 | 4.51 ms | 2 | 459.77 | 90.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 5.06 ms | 2 | 409.71 | 101.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 20 | 4.87 ms | 2 | 425.64 | 97.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 20 | 67.85 us | 0 | 30560.63 | 1.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 20 | 54.48 us | 0 | 38065.17 | 1.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 4.98 ms | 2 | 416.42 | 99.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 20 | 4.48 ms | 2 | 462.38 | 89.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 5.53 ms | 2 | 375.17 | 110.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.47 ms | 2 | 464.22 | 89.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.82 ms | 2 | 429.84 | 96.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.31 ms | 2 | 481.36 | 86.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.36 | 96.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 20 | 4.27 ms | 2 | 485.16 | 85.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 5.27 ms | 2 | 393.12 | 105.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 20 | 4.74 ms | 2 | 437.39 | 94.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.30 ms | 2 | 391.26 | 106.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 20 | 5.40 ms | 2 | 384.28 | 107.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 20 | 64.18 us | 0 | 32309.13 | 1.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 20 | 70.13 us | 0 | 29568.37 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.91 ms | 2 | 422.32 | 98.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 20 | 4.22 ms | 2 | 491.68 | 84.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.09 | 96.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 20 | 4.31 ms | 2 | 480.72 | 86.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.83 ms | 2 | 429.25 | 96.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 20 | 4.48 ms | 2 | 462.77 | 89.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.74 ms | 2 | 437.89 | 94.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 20 | 4.48 ms | 2 | 463.27 | 89.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 5.45 ms | 2 | 380.21 | 109.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 20 | 4.99 ms | 2 | 415.87 | 99.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 5.49 ms | 2 | 377.84 | 109.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 20 | 5.08 ms | 2 | 408.31 | 101.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 20 | 4.93 ms | 2 | 420.85 | 98.54 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 20 | 4.99 ms | 2 | 415.29 | 99.86 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
