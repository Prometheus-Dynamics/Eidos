# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 5 | 6.23 ms | 3 | 332.65 | 31.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 5 | 6.25 ms | 3 | 331.96 | 31.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 5 | 6.30 ms | 3 | 329.03 | 31.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 5 | 6.24 ms | 3 | 332.42 | 31.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 5 | 6.19 ms | 2 | 335.15 | 30.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 5 | 6.30 ms | 3 | 329.05 | 31.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 5 | 6.18 ms | 2 | 335.72 | 30.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 5 | 6.16 ms | 2 | 336.53 | 30.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 5 | 6.18 ms | 2 | 335.75 | 30.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 5 | 6.18 ms | 2 | 335.60 | 30.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 5 | 6.17 ms | 2 | 336.13 | 30.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 5 | 6.16 ms | 2 | 336.61 | 30.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 602.97 | 17.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.47 ms | 1 | 597.78 | 17.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 5 | 3.53 ms | 1 | 587.79 | 17.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 5 | 3.47 ms | 1 | 596.78 | 17.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 5 | 3.47 ms | 1 | 597.23 | 17.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 5 | 3.44 ms | 1 | 602.05 | 17.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.13 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.53 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 5 | 3.45 ms | 1 | 601.05 | 17.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 5 | 3.70 ms | 1 | 559.89 | 18.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 5 | 3.62 ms | 1 | 573.34 | 18.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 605.20 | 17.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 85.58 us | 0 | 24230.24 | 427.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 97.38 us | 0 | 21293.68 | 486.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.10 ms | 1 | 987.33 | 10.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.10 ms | 1 | 985.61 | 10.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.46 ms | 1 | 842.19 | 12.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.38 ms | 1 | 872.38 | 11.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.48 ms | 1 | 835.92 | 12.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.41 ms | 1 | 861.11 | 12.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.40 ms | 1 | 864.61 | 11.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.84 ms | 1 | 730.92 | 14.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 720.57 us | 0 | 2877.72 | 3.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 711.89 us | 0 | 2912.81 | 3.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 714.70 us | 0 | 2901.35 | 3.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 709.83 us | 0 | 2921.26 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 752.52 us | 0 | 2755.53 | 3.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 728.31 us | 0 | 2847.15 | 3.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.94 ms | 0 | 1068.61 | 9.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.94 ms | 0 | 1069.91 | 9.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.03 ms | 0 | 1021.68 | 10.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.05 ms | 0 | 1012.08 | 10.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.26 ms | 1 | 915.55 | 11.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.26 ms | 1 | 917.41 | 11.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.43 ms | 0 | 1448.15 | 7.16 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.44 ms | 0 | 1443.79 | 7.18 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.44 ms | 0 | 1445.01 | 7.18 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.52 ms | 0 | 1365.13 | 7.59 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 1.48 ms | 0 | 1400.94 | 7.40 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 1.46 ms | 0 | 1419.17 | 7.31 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.40 ms | 2 | 383.71 | 27.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.14 ms | 2 | 403.04 | 25.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.20 ms | 2 | 399.08 | 25.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.21 ms | 2 | 398.29 | 26.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.30 ms | 3 | 284.12 | 36.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.30 ms | 3 | 284.00 | 36.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.22 ms | 1 | 935.91 | 11.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 931.57 | 11.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 931.51 | 11.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.22 ms | 1 | 932.75 | 11.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.71 ms | 1 | 763.94 | 13.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.71 ms | 1 | 765.26 | 13.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 919.72 us | 0 | 2254.59 | 4.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 918.31 us | 0 | 2258.07 | 4.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 919.04 us | 0 | 2256.26 | 4.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 921.23 us | 0 | 2250.90 | 4.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 924.06 us | 0 | 2244.02 | 4.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 937.36 us | 0 | 2212.16 | 4.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.62 ms | 3 | 313.16 | 33.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.59 ms | 3 | 314.65 | 32.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.61 ms | 3 | 313.77 | 33.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.52 ms | 3 | 318.05 | 32.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 5 | 9.32 ms | 4 | 222.59 | 46.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 5 | 9.12 ms | 4 | 227.34 | 45.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.48 ms | 2 | 462.83 | 22.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.44 ms | 2 | 467.17 | 22.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.87 ms | 2 | 353.52 | 29.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.87 ms | 2 | 353.51 | 29.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 21.43 ms | 10 | 96.75 | 107.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 21.31 ms | 10 | 97.30 | 106.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 21.12 ms | 10 | 98.18 | 105.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 21.52 ms | 10 | 96.35 | 107.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 23.82 ms | 11 | 87.05 | 119.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 24.26 ms | 11 | 85.47 | 121.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 23.72 ms | 11 | 87.40 | 118.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 24.26 ms | 11 | 85.46 | 121.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 23.70 ms | 11 | 87.48 | 118.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 23.82 ms | 11 | 87.04 | 119.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 24.92 ms | 12 | 83.22 | 124.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 24.89 ms | 12 | 83.32 | 124.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 6.49 ms | 3 | 319.56 | 32.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.74 ms | 3 | 307.66 | 33.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.40 ms | 3 | 323.90 | 32.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 6.40 ms | 3 | 323.80 | 32.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.49 ms | 4 | 244.29 | 42.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 table RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.14 ms | 3 | 254.62 | 40.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 7.10 ms | 3 | 292.18 | 35.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 7.04 ms | 3 | 294.74 | 35.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 7.29 ms | 3 | 284.39 | 36.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 7.03 ms | 3 | 295.08 | 35.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.35 ms | 4 | 248.28 | 41.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 table YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.30 ms | 4 | 249.82 | 41.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 62.95 ms | 30 | 32.94 | 314.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 62.19 ms | 29 | 33.34 | 310.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 62.79 ms | 30 | 33.03 | 313.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 61.99 ms | 29 | 33.45 | 309.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 63.31 ms | 30 | 32.75 | 316.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | sRGB D65 Lab | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 63.91 ms | 30 | 32.45 | 319.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 58.57 ms | 28 | 35.41 | 292.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 58.50 ms | 28 | 35.45 | 292.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 59.15 ms | 28 | 35.05 | 295.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 59.72 ms | 28 | 34.72 | 298.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 61.02 ms | 29 | 33.98 | 305.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | Lab D65 sRGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 60.65 ms | 29 | 34.19 | 303.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 5 | 65.67 us | 0 | 31576.06 | 328.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 5 | 61.81 us | 0 | 33545.80 | 309.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 35.63 ms | 17 | 58.19 | 178.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 34.04 ms | 16 | 60.92 | 170.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 33.74 ms | 16 | 61.47 | 168.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 33.58 ms | 16 | 61.75 | 167.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 34.13 ms | 16 | 60.76 | 170.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 34.20 ms | 16 | 60.63 | 171.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 5 | 52.67 us | 0 | 39368.17 | 263.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 5 | 51.24 us | 0 | 40471.54 | 256.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 31.42 ms | 15 | 65.99 | 157.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 31.60 ms | 15 | 65.62 | 157.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 31.44 ms | 15 | 65.95 | 157.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 31.39 ms | 15 | 66.06 | 156.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 31.55 ms | 15 | 65.73 | 157.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 31.45 ms | 15 | 65.94 | 157.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 5 | 52.00 us | 0 | 39876.92 | 260.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 5 | 54.86 us | 0 | 37796.65 | 274.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 32.53 ms | 15 | 63.75 | 162.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 32.43 ms | 15 | 63.94 | 162.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.51 ms | 15 | 63.79 | 162.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 32.42 ms | 15 | 63.95 | 162.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 32.63 ms | 15 | 63.54 | 163.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 32.79 ms | 15 | 63.23 | 163.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 5 | 54.69 us | 0 | 37914.14 | 273.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 5 | 90.08 us | 0 | 23019.79 | 450.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 32.85 ms | 15 | 63.12 | 164.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 34.30 ms | 16 | 60.46 | 171.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 32.70 ms | 15 | 63.41 | 163.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 32.60 ms | 15 | 63.62 | 162.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 33.05 ms | 15 | 62.75 | 165.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 32.73 ms | 15 | 63.36 | 163.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.84 ms | 2 | 428.04 | 24.22 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.84 ms | 2 | 428.17 | 24.21 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
