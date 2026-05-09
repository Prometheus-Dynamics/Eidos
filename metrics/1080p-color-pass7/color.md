# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 5 | 5.66 ms | 2 | 366.10 | 28.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.74 ms | 2 | 361.16 | 28.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.74 ms | 2 | 361.27 | 28.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 5 | 5.75 ms | 2 | 360.49 | 28.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 5 | 5.58 ms | 2 | 371.57 | 27.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 5 | 5.57 ms | 2 | 372.04 | 27.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 5 | 5.67 ms | 2 | 365.60 | 28.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 5 | 5.60 ms | 2 | 370.06 | 28.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 5 | 6.19 ms | 2 | 334.98 | 30.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 5 | 6.36 ms | 3 | 326.07 | 31.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 5 | 5.61 ms | 2 | 369.39 | 28.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 5 | 5.61 ms | 2 | 369.75 | 28.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.50 ms | 1 | 592.53 | 17.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.46 ms | 1 | 598.92 | 17.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 5 | 3.45 ms | 1 | 600.35 | 17.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.58 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 605.05 | 17.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 604.40 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 5 | 3.62 ms | 1 | 572.72 | 18.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 5 | 3.43 ms | 1 | 605.27 | 17.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 5 | 3.55 ms | 1 | 583.33 | 17.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 5 | 3.48 ms | 1 | 595.63 | 17.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 5 | 3.54 ms | 1 | 586.19 | 17.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 5 | 3.52 ms | 1 | 588.86 | 17.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 76.51 us | 0 | 27103.40 | 382.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 86.60 us | 0 | 23945.40 | 432.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 5 | 2.15 ms | 1 | 963.58 | 10.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 5 | 2.04 ms | 0 | 1016.99 | 10.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.41 ms | 1 | 858.65 | 12.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.37 ms | 1 | 875.46 | 11.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.45 ms | 1 | 847.15 | 12.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.41 ms | 1 | 859.69 | 12.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.47 ms | 1 | 837.82 | 12.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.45 ms | 1 | 846.60 | 12.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 710.43 us | 0 | 2918.78 | 3.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 713.14 us | 0 | 2907.72 | 3.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 722.96 us | 0 | 2868.22 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 711.51 us | 0 | 2914.37 | 3.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 718.59 us | 0 | 2885.65 | 3.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 721.46 us | 0 | 2874.16 | 3.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.86 ms | 0 | 1116.60 | 9.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.84 ms | 0 | 1129.38 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.84 ms | 0 | 1126.44 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.84 ms | 0 | 1125.92 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.66 ms | 1 | 780.39 | 13.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.65 ms | 1 | 781.49 | 13.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 1.26 ms | 0 | 1649.11 | 6.29 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1636.36 | 6.34 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1630.85 | 6.36 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 1.27 ms | 0 | 1631.46 | 6.36 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 1.25 ms | 0 | 1655.04 | 6.26 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 1.26 ms | 0 | 1652.12 | 6.28 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 5.21 ms | 2 | 397.86 | 26.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 5.20 ms | 2 | 398.94 | 25.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 5.41 ms | 2 | 383.13 | 27.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 5.38 ms | 2 | 385.21 | 26.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 7.25 ms | 3 | 286.03 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 7.34 ms | 3 | 282.42 | 36.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 2.32 ms | 1 | 892.02 | 11.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 2.22 ms | 1 | 935.15 | 11.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 2.23 ms | 1 | 928.43 | 11.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 2.26 ms | 1 | 918.22 | 11.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 2.68 ms | 1 | 773.39 | 13.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 2.71 ms | 1 | 763.95 | 13.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 704.29 us | 0 | 2944.25 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 704.88 us | 0 | 2941.80 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 704.05 us | 0 | 2945.26 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 703.70 us | 0 | 2946.71 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 704.87 us | 0 | 2941.84 | 3.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 724.34 us | 0 | 2862.73 | 3.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.61 ms | 3 | 313.58 | 33.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.65 ms | 3 | 312.05 | 33.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.62 ms | 3 | 313.36 | 33.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.59 ms | 3 | 314.57 | 32.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 5 | 9.16 ms | 4 | 226.29 | 45.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 5 | 9.11 ms | 4 | 227.60 | 45.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 4.50 ms | 2 | 460.44 | 22.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 4.48 ms | 2 | 463.20 | 22.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 5.94 ms | 2 | 349.31 | 29.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 5.88 ms | 2 | 352.59 | 29.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 11.40 ms | 5 | 181.87 | 57.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 10.81 ms | 5 | 191.90 | 54.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 10.69 ms | 5 | 193.90 | 53.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 10.62 ms | 5 | 195.17 | 53.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 11.86 ms | 5 | 174.85 | 59.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 11.38 ms | 5 | 182.16 | 56.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 15.08 ms | 7 | 137.48 | 75.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 14.84 ms | 7 | 139.74 | 74.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 14.80 ms | 7 | 140.06 | 74.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 14.72 ms | 7 | 140.84 | 73.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 16.79 ms | 8 | 123.50 | 83.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 16.77 ms | 8 | 123.64 | 83.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 6.43 ms | 3 | 322.68 | 32.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 6.42 ms | 3 | 322.79 | 32.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 6.60 ms | 3 | 313.99 | 33.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 6.57 ms | 3 | 315.74 | 32.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.17 ms | 3 | 253.67 | 40.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.24 ms | 3 | 251.55 | 41.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 7.09 ms | 3 | 292.61 | 35.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 7.08 ms | 3 | 292.92 | 35.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 7.07 ms | 3 | 293.42 | 35.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 7.09 ms | 3 | 292.29 | 35.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 8.24 ms | 3 | 251.65 | 41.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 8.21 ms | 3 | 252.47 | 41.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 61.83 ms | 29 | 33.54 | 309.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 62.01 ms | 29 | 33.44 | 310.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 61.66 ms | 29 | 33.63 | 308.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 61.52 ms | 29 | 33.70 | 307.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 63.54 ms | 30 | 32.63 | 317.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 63.52 ms | 30 | 32.65 | 317.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 5 | 58.73 ms | 28 | 35.30 | 293.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 5 | 58.81 ms | 28 | 35.26 | 294.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 5 | 58.59 ms | 28 | 35.39 | 292.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 5 | 58.80 ms | 28 | 35.27 | 294.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 5 | 61.30 ms | 29 | 33.83 | 306.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 5 | 60.39 ms | 29 | 34.34 | 301.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 5 | 54.13 us | 0 | 38306.36 | 270.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 5 | 52.53 us | 0 | 39474.59 | 262.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 5 | 48.56 ms | 23 | 42.70 | 242.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 5 | 48.20 ms | 23 | 43.02 | 240.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 5 | 47.85 ms | 23 | 43.33 | 239.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 5 | 47.65 ms | 22 | 43.52 | 238.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 5 | 48.54 ms | 23 | 42.72 | 242.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 5 | 48.09 ms | 23 | 43.12 | 240.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 5 | 52.43 us | 0 | 39552.89 | 262.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 5 | 53.15 us | 0 | 39012.64 | 265.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 5 | 48.08 ms | 23 | 43.12 | 240.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 5 | 48.10 ms | 23 | 43.11 | 240.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 5 | 48.43 ms | 23 | 42.82 | 242.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 5 | 47.88 ms | 23 | 43.30 | 239.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 5 | 48.14 ms | 23 | 43.08 | 240.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 5 | 48.22 ms | 23 | 43.00 | 241.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 5 | 51.48 us | 0 | 40279.72 | 257.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 5 | 52.13 us | 0 | 39780.53 | 260.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 5 | 47.76 ms | 23 | 43.41 | 238.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 5 | 47.90 ms | 23 | 43.29 | 239.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 5 | 47.61 ms | 22 | 43.55 | 238.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 5 | 48.03 ms | 23 | 43.17 | 240.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 5 | 48.69 ms | 23 | 42.59 | 243.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 5 | 48.29 ms | 23 | 42.94 | 241.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 5 | 54.92 us | 0 | 37759.49 | 274.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 5 | 62.94 us | 0 | 32945.66 | 314.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 5 | 47.77 ms | 23 | 43.41 | 238.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 5 | 47.81 ms | 23 | 43.37 | 239.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 5 | 48.21 ms | 23 | 43.02 | 241.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 5 | 48.26 ms | 23 | 42.96 | 241.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 5 | 48.28 ms | 23 | 42.95 | 241.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 5 | 48.21 ms | 23 | 43.01 | 241.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.92 ms | 2 | 421.56 | 24.59 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 5 | 4.86 ms | 2 | 426.53 | 24.31 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
