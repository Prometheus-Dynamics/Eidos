# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 948.14 us | 0 | 2187.02 | 9.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 940.90 us | 0 | 2203.84 | 9.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 912.68 us | 0 | 2272.00 | 9.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 908.81 us | 0 | 2281.66 | 9.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 809.60 us | 0 | 2561.28 | 8.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 806.05 us | 0 | 2572.55 | 8.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 828.09 us | 0 | 2504.08 | 8.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 824.16 us | 0 | 2516.02 | 8.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 882.31 us | 0 | 2350.20 | 8.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 875.12 us | 0 | 2369.51 | 8.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 860.57 us | 0 | 2409.57 | 8.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 850.80 us | 0 | 2437.22 | 8.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.79 ms | 1 | 546.48 | 37.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.39 | 38.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 558.86 | 37.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.80 ms | 1 | 545.16 | 38.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.74 ms | 1 | 555.00 | 37.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 557.51 | 37.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.70 ms | 1 | 559.93 | 37.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.74 ms | 1 | 554.53 | 37.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.70 ms | 1 | 559.89 | 37.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.66 ms | 1 | 566.22 | 36.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.66 ms | 1 | 566.59 | 36.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.69 | 38.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 98.11 us | 0 | 21134.38 | 981.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 93.64 us | 0 | 22143.44 | 936.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 971.82 | 21.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 984.63 | 21.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 785.24 | 26.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.51 ms | 1 | 824.80 | 25.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.59 ms | 1 | 800.91 | 25.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.61 ms | 1 | 794.17 | 26.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 828.91 | 25.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.60 ms | 1 | 798.53 | 25.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 750.86 us | 0 | 2761.65 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 760.11 us | 0 | 2728.02 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 761.29 us | 0 | 2723.80 | 7.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 786.47 us | 0 | 2636.58 | 7.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 753.63 us | 0 | 2751.49 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 773.00 us | 0 | 2682.55 | 7.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1054.45 | 19.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1033.42 | 20.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.13 | 19.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.00 ms | 0 | 1038.00 | 19.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.92 ms | 1 | 709.67 | 29.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.83 ms | 1 | 732.52 | 28.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.33 ms | 0 | 1557.89 | 13.31 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.34 ms | 0 | 1549.25 | 13.38 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.32 ms | 0 | 1568.76 | 13.22 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.29 ms | 0 | 1602.39 | 12.94 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.29 ms | 0 | 1602.30 | 12.94 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.27 ms | 0 | 1630.12 | 12.72 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 379.65 | 54.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.56 ms | 2 | 372.76 | 55.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 379.03 | 54.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.48 ms | 2 | 378.70 | 54.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.77 ms | 3 | 266.89 | 77.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.84 ms | 3 | 264.32 | 78.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 848.68 | 24.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.96 | 24.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.63 | 24.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.43 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 712.80 | 29.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.02 ms | 1 | 687.19 | 30.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 760.94 us | 0 | 2725.05 | 7.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 761.12 us | 0 | 2724.41 | 7.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 722.55 us | 0 | 2869.82 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 736.67 us | 0 | 2814.82 | 7.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 720.84 us | 0 | 2876.65 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 720.55 us | 0 | 2877.81 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1804.56 | 11.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1788.36 | 11.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1811.59 | 11.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1769.25 | 11.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1302.92 | 15.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.59 ms | 0 | 1300.53 | 15.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.26 ms | 1 | 636.67 | 32.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.36 ms | 1 | 617.47 | 33.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.33 ms | 1 | 622.53 | 33.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.32 ms | 1 | 623.64 | 33.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.49 ms | 3 | 276.83 | 74.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.19 ms | 3 | 288.49 | 71.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.76 | 73.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.40 ms | 3 | 280.15 | 74.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.43 ms | 3 | 279.25 | 74.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.39 ms | 3 | 280.55 | 73.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.57 ms | 3 | 273.85 | 75.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.59 ms | 3 | 273.28 | 75.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.36 | 74.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.76 ms | 3 | 267.09 | 77.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.46 | 48.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.02 ms | 2 | 413.47 | 50.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.18 | 52.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.51 | 52.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.69 ms | 2 | 364.49 | 56.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.84 | 52.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.53 ms | 2 | 375.31 | 55.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.66 ms | 2 | 366.14 | 56.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.92 ms | 2 | 350.38 | 59.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.25 ms | 3 | 331.87 | 62.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.11 ms | 2 | 339.63 | 61.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.10 ms | 2 | 339.83 | 61.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 780.15 | 26.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 3.56 ms | 1 | 583.03 | 35.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.18 ms | 2 | 400.32 | 51.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.47 ms | 2 | 379.30 | 54.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.48 ms | 2 | 378.16 | 54.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.28 ms | 1 | 911.00 | 22.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.04 ms | 2 | 343.49 | 60.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.71 ms | 1 | 766.15 | 27.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.89 | 53.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.41 ms | 2 | 382.97 | 54.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.99 | 53.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.39 ms | 2 | 384.99 | 53.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.30 | 52.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 385.80 | 53.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.74 ms | 2 | 361.28 | 57.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.25 | 54.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.89 ms | 2 | 351.99 | 58.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.84 ms | 2 | 355.13 | 58.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.43 ms | 4 | 220.00 | 94.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.77 ms | 4 | 212.31 | 97.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 9.12 ms | 4 | 227.47 | 91.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 9.03 ms | 4 | 229.57 | 90.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.80 ms | 4 | 235.58 | 88.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.70 ms | 4 | 238.47 | 86.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 8.25 ms | 3 | 251.35 | 82.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 8.10 ms | 3 | 255.90 | 81.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 8.19 ms | 3 | 253.13 | 81.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 8.17 ms | 3 | 253.88 | 81.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.53 | 71.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.10 ms | 3 | 291.91 | 71.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.16 ms | 3 | 289.54 | 71.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.69 ms | 3 | 269.70 | 76.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.39 ms | 3 | 324.71 | 63.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.02 | 62.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.01 | 68.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.22 ms | 2 | 333.53 | 62.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.46 | 67.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.36 ms | 3 | 326.16 | 63.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 57.14 us | 0 | 36292.36 | 571.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 58.19 us | 0 | 35635.60 | 581.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.45 | 45.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 4.77 ms | 2 | 434.56 | 47.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 4.51 ms | 2 | 460.12 | 45.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.27 | 46.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 423.66 | 48.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 462.19 | 44.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 5.07 ms | 2 | 409.08 | 50.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 4.42 ms | 2 | 469.61 | 44.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 6.00 ms | 2 | 345.39 | 60.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.41 | 51.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 6.30 ms | 3 | 328.96 | 63.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.70 | 52.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 61.44 us | 0 | 33752.75 | 614.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 70.70 us | 0 | 29330.39 | 706.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.14 | 48.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.84 | 44.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.55 | 49.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.10 | 44.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.77 | 49.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 440.96 | 47.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.30 | 49.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 4.71 ms | 2 | 439.80 | 47.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 5.73 ms | 2 | 362.11 | 57.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 5.04 ms | 2 | 411.14 | 50.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 6.05 ms | 2 | 342.58 | 60.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.02 | 52.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 57.86 us | 0 | 35840.71 | 578.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 77.91 us | 0 | 26614.30 | 779.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 423.18 | 49.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 441.45 | 46.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.45 | 48.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.46 ms | 2 | 464.88 | 44.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.95 ms | 2 | 418.71 | 49.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.64 ms | 2 | 446.61 | 46.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 426.26 | 48.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.68 ms | 2 | 442.91 | 46.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 5.71 ms | 2 | 363.31 | 57.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 433.16 | 47.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 6.28 ms | 3 | 330.39 | 62.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 5.22 ms | 2 | 397.06 | 52.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 71.91 us | 0 | 28836.85 | 719.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 57.55 us | 0 | 36031.90 | 575.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.92 | 44.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 444.43 | 46.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.95 | 44.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.75 | 47.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.94 ms | 2 | 419.92 | 49.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.71 | 45.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 5.01 ms | 2 | 414.20 | 50.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.79 | 47.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 6.56 ms | 3 | 316.26 | 65.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 5.18 ms | 2 | 400.35 | 51.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 6.30 ms | 3 | 329.35 | 62.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.99 | 52.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.53 | 50.63 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 402.01 | 51.58 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
