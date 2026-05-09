# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 5 | 5.67 ms | 2 | 365.63 | 28.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.69 ms | 2 | 364.69 | 28.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.90 ms | 2 | 351.57 | 29.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 5 | 5.74 ms | 2 | 360.96 | 28.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.62 ms | 2 | 368.81 | 28.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 5 | 5.58 ms | 2 | 371.46 | 27.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 5 | 7.19 ms | 3 | 288.59 | 35.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.64 ms | 2 | 367.46 | 28.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 5 | 5.70 ms | 2 | 363.85 | 28.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 5 | 5.69 ms | 2 | 364.62 | 28.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 5 | 5.69 ms | 2 | 364.70 | 28.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 5 | 5.63 ms | 2 | 368.44 | 28.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 603.49 | 17.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.47 ms | 1 | 598.07 | 17.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 5 | 3.50 ms | 1 | 592.08 | 17.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 5 | 3.49 ms | 1 | 593.68 | 17.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 602.00 | 17.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 603.86 | 17.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 602.28 | 17.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 603.80 | 17.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 5 | 3.45 ms | 1 | 601.30 | 17.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 5 | 3.68 ms | 1 | 563.69 | 18.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 5 | 3.54 ms | 1 | 585.85 | 17.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 5 | 3.46 ms | 1 | 600.05 | 17.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 78.33 us | 0 | 26472.28 | 391.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 87.67 us | 0 | 23653.68 | 438.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.05 ms | 0 | 1010.61 | 10.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.05 ms | 0 | 1011.70 | 10.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.43 ms | 1 | 851.73 | 12.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.39 ms | 1 | 868.86 | 11.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.42 ms | 1 | 856.49 | 12.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.41 ms | 1 | 859.78 | 12.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.39 ms | 1 | 868.63 | 11.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.38 ms | 1 | 869.69 | 11.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 711.47 us | 0 | 2914.51 | 3.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 709.73 us | 0 | 2921.66 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 721.23 us | 0 | 2875.10 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 721.17 us | 0 | 2875.34 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 728.75 us | 0 | 2845.42 | 3.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 751.63 us | 0 | 2758.82 | 3.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.93 ms | 0 | 1073.35 | 9.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.93 ms | 0 | 1074.48 | 9.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.95 ms | 0 | 1066.05 | 9.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.94 ms | 0 | 1070.76 | 9.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.34 ms | 1 | 888.01 | 11.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.40 ms | 1 | 863.15 | 12.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.22 ms | 0 | 1696.36 | 6.11 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.21 ms | 0 | 1720.56 | 6.03 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.21 ms | 0 | 1717.93 | 6.04 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.21 ms | 0 | 1708.79 | 6.07 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 1.25 ms | 0 | 1661.39 | 6.24 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 1.25 ms | 0 | 1659.14 | 6.25 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.19 ms | 2 | 399.89 | 25.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.45 ms | 3 | 321.64 | 32.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.16 ms | 2 | 401.94 | 25.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.27 ms | 2 | 393.24 | 26.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.35 ms | 3 | 281.97 | 36.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.30 ms | 3 | 284.06 | 36.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 930.20 | 11.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 931.39 | 11.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 929.64 | 11.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 930.79 | 11.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.71 ms | 1 | 764.56 | 13.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.68 ms | 1 | 774.37 | 13.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 708.59 us | 0 | 2926.37 | 3.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 705.01 us | 0 | 2941.24 | 3.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 704.45 us | 0 | 2943.56 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 705.10 us | 0 | 2940.88 | 3.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 707.00 us | 0 | 2932.96 | 3.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 701.55 us | 0 | 2955.74 | 3.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.37 ms | 3 | 325.32 | 31.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.38 ms | 3 | 325.20 | 31.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.45 ms | 3 | 321.56 | 32.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.44 ms | 3 | 322.16 | 32.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 5 | 9.30 ms | 4 | 223.07 | 46.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 5 | 9.30 ms | 4 | 222.88 | 46.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.75 ms | 2 | 436.98 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.74 ms | 2 | 437.67 | 23.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.99 ms | 2 | 346.35 | 29.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.92 ms | 2 | 350.48 | 29.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 11.58 ms | 5 | 178.99 | 57.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 10.91 ms | 5 | 190.03 | 54.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 10.62 ms | 5 | 195.19 | 53.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 11.08 ms | 5 | 187.18 | 55.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 11.65 ms | 5 | 178.04 | 58.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 11.38 ms | 5 | 182.26 | 56.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 14.90 ms | 7 | 139.20 | 74.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 14.50 ms | 6 | 143.00 | 72.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 14.88 ms | 7 | 139.37 | 74.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 15.11 ms | 7 | 137.20 | 75.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 15.58 ms | 7 | 133.06 | 77.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 16.06 ms | 7 | 129.15 | 80.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 6.39 ms | 3 | 324.43 | 31.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.39 ms | 3 | 324.61 | 31.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.47 ms | 3 | 320.51 | 32.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 6.44 ms | 3 | 321.94 | 32.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.07 ms | 3 | 256.96 | 40.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.15 ms | 3 | 254.56 | 40.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 7.50 ms | 3 | 276.53 | 37.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 7.33 ms | 3 | 283.03 | 36.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 7.34 ms | 3 | 282.37 | 36.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 7.36 ms | 3 | 281.86 | 36.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.55 ms | 4 | 242.66 | 42.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.52 ms | 4 | 243.37 | 42.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 61.24 ms | 29 | 33.86 | 306.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 61.46 ms | 29 | 33.74 | 307.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 60.92 ms | 29 | 34.04 | 304.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 60.74 ms | 29 | 34.14 | 303.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 65.18 ms | 31 | 31.81 | 325.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 63.44 ms | 30 | 32.68 | 317.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 58.45 ms | 28 | 35.48 | 292.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 59.42 ms | 28 | 34.90 | 297.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 58.59 ms | 28 | 35.39 | 292.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 58.69 ms | 28 | 35.33 | 293.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 59.24 ms | 28 | 35.00 | 296.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 60.15 ms | 29 | 34.47 | 300.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 5 | 58.72 us | 0 | 35310.95 | 293.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 5 | 57.99 us | 0 | 35760.36 | 289.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 31.10 ms | 14 | 66.68 | 155.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 30.16 ms | 14 | 68.76 | 150.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 30.56 ms | 14 | 67.86 | 152.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 30.41 ms | 14 | 68.18 | 152.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 31.08 ms | 14 | 66.72 | 155.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 31.83 ms | 15 | 65.15 | 159.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 5 | 52.48 us | 0 | 39509.18 | 262.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 5 | 56.11 us | 0 | 36957.30 | 280.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 30.24 ms | 14 | 68.57 | 151.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 30.97 ms | 14 | 66.95 | 154.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 30.68 ms | 14 | 67.58 | 153.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 30.53 ms | 14 | 67.93 | 152.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 31.14 ms | 15 | 66.59 | 155.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 31.27 ms | 15 | 66.32 | 156.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 5 | 54.07 us | 0 | 38348.87 | 270.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 5 | 54.93 us | 0 | 37752.61 | 274.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 30.56 ms | 14 | 67.86 | 152.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 30.37 ms | 14 | 68.27 | 151.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 30.41 ms | 14 | 68.18 | 152.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 30.90 ms | 14 | 67.11 | 154.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 31.31 ms | 15 | 66.24 | 156.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 31.55 ms | 15 | 65.73 | 157.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 5 | 52.44 us | 0 | 39543.84 | 262.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 5 | 58.48 us | 0 | 35457.06 | 292.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 30.35 ms | 14 | 68.32 | 151.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 30.55 ms | 14 | 67.87 | 152.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 30.43 ms | 14 | 68.15 | 152.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 30.20 ms | 14 | 68.67 | 150.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 31.56 ms | 15 | 65.70 | 157.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 31.49 ms | 15 | 65.85 | 157.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 5 | 5.27 ms | 2 | 393.48 | 26.35 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 5 | 5.28 ms | 2 | 392.96 | 26.38 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
