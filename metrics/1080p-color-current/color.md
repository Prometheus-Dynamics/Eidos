# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 5 | 5.63 ms | 2 | 368.45 | 28.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.64 ms | 2 | 367.37 | 28.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.83 ms | 2 | 355.63 | 29.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 5 | 6.05 ms | 2 | 342.75 | 30.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.66 ms | 2 | 366.14 | 28.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 5 | 5.59 ms | 2 | 370.80 | 27.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 5 | 5.61 ms | 2 | 369.88 | 28.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.56 ms | 2 | 372.81 | 27.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 5 | 5.70 ms | 2 | 363.95 | 28.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 5 | 5.72 ms | 2 | 362.36 | 28.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 5 | 5.63 ms | 2 | 368.52 | 28.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 5 | 5.62 ms | 2 | 368.67 | 28.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 602.63 | 17.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.45 ms | 1 | 600.57 | 17.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 5 | 3.46 ms | 1 | 600.03 | 17.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 5 | 3.46 ms | 1 | 599.83 | 17.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 603.78 | 17.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 5 | 3.47 ms | 1 | 596.73 | 17.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.68 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.27 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 5 | 3.55 ms | 1 | 583.85 | 17.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 5 | 3.56 ms | 1 | 582.78 | 17.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 5 | 3.49 ms | 1 | 593.64 | 17.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 5 | 3.48 ms | 1 | 596.03 | 17.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 77.97 us | 0 | 26595.87 | 389.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 86.39 us | 0 | 24004.17 | 431.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.04 ms | 0 | 1014.25 | 10.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.05 ms | 0 | 1013.60 | 10.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.37 ms | 1 | 873.56 | 11.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.36 ms | 1 | 879.56 | 11.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.42 ms | 1 | 855.62 | 12.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.43 ms | 1 | 854.08 | 12.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.42 ms | 1 | 857.09 | 12.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.38 ms | 1 | 870.20 | 11.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 711.88 us | 0 | 2912.87 | 3.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 707.89 us | 0 | 2929.25 | 3.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 711.16 us | 0 | 2915.80 | 3.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 709.46 us | 0 | 2922.78 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 722.84 us | 0 | 2868.70 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 722.88 us | 0 | 2868.51 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.96 ms | 0 | 1058.10 | 9.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.94 ms | 0 | 1068.71 | 9.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.95 ms | 0 | 1062.29 | 9.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.95 ms | 0 | 1065.07 | 9.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.72 ms | 1 | 761.37 | 13.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.69 ms | 1 | 769.51 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1628.02 | 6.37 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1633.21 | 6.35 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.26 ms | 0 | 1639.24 | 6.32 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1631.89 | 6.35 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 1.32 ms | 0 | 1573.55 | 6.59 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 1.31 ms | 0 | 1583.32 | 6.55 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.16 ms | 2 | 402.08 | 25.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.49 ms | 2 | 377.96 | 27.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.30 ms | 2 | 391.20 | 26.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.20 ms | 2 | 398.54 | 26.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.45 ms | 3 | 278.36 | 37.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.38 ms | 3 | 280.88 | 36.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.22 ms | 1 | 935.93 | 11.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 929.14 | 11.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.28 ms | 1 | 907.64 | 11.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.33 ms | 1 | 889.27 | 11.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.74 ms | 1 | 758.15 | 13.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.75 ms | 1 | 754.98 | 13.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 709.29 us | 0 | 2923.47 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 715.62 us | 0 | 2897.65 | 3.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 709.00 us | 0 | 2924.67 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 708.93 us | 0 | 2924.95 | 3.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 705.10 us | 0 | 2940.85 | 3.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 723.89 us | 0 | 2864.50 | 3.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.84 ms | 3 | 303.22 | 34.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.62 ms | 3 | 313.28 | 33.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.53 ms | 3 | 317.55 | 32.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.52 ms | 3 | 318.24 | 32.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 5 | 9.29 ms | 4 | 223.14 | 46.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 5 | 9.43 ms | 4 | 219.87 | 47.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.67 ms | 2 | 444.27 | 23.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.59 ms | 2 | 451.61 | 22.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 6.09 ms | 2 | 340.54 | 30.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.91 ms | 2 | 350.62 | 29.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 24.74 ms | 11 | 83.83 | 123.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 24.90 ms | 12 | 83.26 | 124.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 26.93 ms | 12 | 77.00 | 134.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 26.65 ms | 12 | 77.80 | 133.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 25.91 ms | 12 | 80.04 | 129.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 27.58 ms | 13 | 75.20 | 137.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 23.41 ms | 11 | 88.59 | 117.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 23.52 ms | 11 | 88.16 | 117.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 23.44 ms | 11 | 88.48 | 117.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 23.48 ms | 11 | 88.30 | 117.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 25.40 ms | 12 | 81.63 | 127.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 24.74 ms | 11 | 83.82 | 123.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 22.30 ms | 10 | 92.99 | 111.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 23.08 ms | 11 | 89.83 | 115.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 22.12 ms | 10 | 93.76 | 110.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 22.11 ms | 10 | 93.80 | 110.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 23.07 ms | 11 | 89.89 | 115.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 22.85 ms | 11 | 90.75 | 114.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 19.26 ms | 9 | 107.67 | 96.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 19.25 ms | 9 | 107.71 | 96.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 19.25 ms | 9 | 107.71 | 96.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 19.24 ms | 9 | 107.76 | 96.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 20.40 ms | 9 | 101.62 | 102.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 20.40 ms | 9 | 101.64 | 102.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 62.15 ms | 29 | 33.36 | 310.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 61.94 ms | 29 | 33.48 | 309.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 61.71 ms | 29 | 33.60 | 308.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 61.74 ms | 29 | 33.58 | 308.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 63.44 ms | 30 | 32.68 | 317.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 63.45 ms | 30 | 32.68 | 317.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 59.51 ms | 28 | 34.84 | 297.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 59.22 ms | 28 | 35.02 | 296.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 59.57 ms | 28 | 34.81 | 297.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 59.63 ms | 28 | 34.78 | 298.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 61.48 ms | 29 | 33.73 | 307.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 61.53 ms | 29 | 33.70 | 307.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 5 | 52.54 us | 0 | 39470.08 | 262.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 5 | 51.41 us | 0 | 40333.00 | 257.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 33.75 ms | 16 | 61.43 | 168.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 33.27 ms | 16 | 62.32 | 166.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 33.38 ms | 16 | 62.12 | 166.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 33.66 ms | 16 | 61.61 | 168.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 33.68 ms | 16 | 61.57 | 168.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 33.48 ms | 16 | 61.94 | 167.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 5 | 53.38 us | 0 | 38848.92 | 266.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 5 | 51.41 us | 0 | 40337.70 | 257.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 31.57 ms | 15 | 65.69 | 157.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 31.86 ms | 15 | 65.09 | 159.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 31.67 ms | 15 | 65.47 | 158.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 31.72 ms | 15 | 65.38 | 158.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 32.09 ms | 15 | 64.62 | 160.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 31.80 ms | 15 | 65.20 | 159.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 5 | 51.71 us | 0 | 40103.66 | 258.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 5 | 53.74 us | 0 | 38587.22 | 268.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 32.57 ms | 15 | 63.66 | 162.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 32.47 ms | 15 | 63.87 | 162.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.89 ms | 15 | 63.04 | 164.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 32.56 ms | 15 | 63.68 | 162.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 32.63 ms | 15 | 63.55 | 163.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 32.90 ms | 15 | 63.03 | 164.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 5 | 58.92 us | 0 | 35191.09 | 294.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 5 | 60.52 us | 0 | 34263.05 | 302.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 31.86 ms | 15 | 65.08 | 159.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 31.98 ms | 15 | 64.85 | 159.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.39 ms | 15 | 64.03 | 161.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 31.93 ms | 15 | 64.95 | 159.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 32.10 ms | 15 | 64.60 | 160.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 32.31 ms | 15 | 64.18 | 161.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.85 ms | 2 | 427.92 | 24.23 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.85 ms | 2 | 427.30 | 24.26 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
