# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 32x32 | 1 | 2.20 us | 2 | 465.45 | 2.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 32x32 | 1 | 1.26 us | 1 | 812.70 | 1.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 32x32 | 1 | 1.29 us | 1 | 793.80 | 1.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 32x32 | 1 | 1.20 us | 1 | 853.33 | 1.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 32x32 | 1 | 1.43 us | 1 | 716.08 | 1.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 32x32 | 1 | 1.24 us | 1 | 825.81 | 1.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 32x32 | 1 | 1.28 us | 1 | 800.00 | 1.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 32x32 | 1 | 1.23 us | 1 | 832.52 | 1.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 32x32 | 1 | 1.26 us | 1 | 812.70 | 1.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 32x32 | 1 | 1.21 us | 1 | 846.28 | 1.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 32x32 | 1 | 1.39 us | 1 | 736.69 | 1.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 32x32 | 1 | 1.36 us | 1 | 752.94 | 1.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 32x32 | 1 | 2.85 us | 2 | 359.30 | 2.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 32x32 | 1 | 2.30 us | 2 | 445.22 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 32x32 | 1 | 2.33 us | 2 | 439.48 | 2.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 32x32 | 1 | 2.25 us | 2 | 455.11 | 2.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 32x32 | 1 | 2.31 us | 2 | 443.29 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 32x32 | 1 | 2.23 us | 2 | 459.19 | 2.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 32x32 | 1 | 2.28 us | 2 | 449.12 | 2.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 32x32 | 1 | 2.33 us | 2 | 439.48 | 2.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 32x32 | 1 | 2.32 us | 2 | 441.38 | 2.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 32x32 | 1 | 2.22 us | 2 | 461.26 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 32x32 | 1 | 2.28 us | 2 | 449.12 | 2.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 32x32 | 1 | 2.25 us | 2 | 455.11 | 2.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.47 us | 1 | 696.60 | 1.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 32x32 | 1 | 1.20 us | 1 | 853.33 | 1.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.71 us | 1 | 598.83 | 1.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 32x32 | 1 | 1.51 us | 1 | 678.15 | 1.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.53 us | 2 | 404.74 | 2.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.01 us | 1 | 509.45 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.05 us | 2 | 499.51 | 2.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.03 us | 1 | 504.43 | 2.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.07 us | 2 | 494.69 | 2.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.08 us | 2 | 492.31 | 2.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 32x32 | 1 | 800 ns | 0 | 1280.00 | 800 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 620 ns | 0 | 1651.61 | 620 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 640 ns | 0 | 1600.00 | 640 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 32x32 | 1 | 600 ns | 0 | 1706.67 | 600 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 32x32 | 1 | 580 ns | 0 | 1765.52 | 580 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 32x32 | 1 | 610 ns | 0 | 1678.69 | 610 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 32x32 | 1 | 5.27 us | 5 | 194.31 | 5.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.27 us | 1 | 806.30 | 1.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.25 us | 1 | 819.20 | 1.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.22 us | 1 | 839.34 | 1.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 32x32 | 1 | 1.70 us | 1 | 602.35 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.70 us | 1 | 602.35 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 32x32 | 1 | 58.17 us | 56 | 17.60 | 58.17 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 40.20 us | 39 | 25.47 | 40.20 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 48.37 us | 47 | 21.17 | 48.37 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 32x32 | 1 | 32.71 us | 31 | 31.31 | 32.71 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 32x32 | 1 | 4.59 us | 4 | 223.05 | 4.59 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 32x32 | 1 | 3.04 us | 2 | 336.84 | 3.04 us | 256.00 KiB | 256.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 32x32 | 1 | 3.22 us | 3 | 318.01 | 3.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.94 us | 2 | 348.30 | 2.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.96 us | 2 | 345.95 | 2.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.93 us | 2 | 349.49 | 2.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 32x32 | 1 | 4.07 us | 3 | 251.60 | 4.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 32x32 | 1 | 4.00 us | 3 | 256.00 | 4.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.00 us | 1 | 512.00 | 2.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.72 us | 1 | 595.35 | 1.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.77 us | 1 | 578.53 | 1.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.58 us | 1 | 648.10 | 1.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.13 us | 2 | 480.75 | 2.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.07 us | 2 | 494.69 | 2.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 32x32 | 1 | 1.08 us | 1 | 948.15 | 1.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 840 ns | 0 | 1219.05 | 840 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 32x32 | 1 | 780 ns | 0 | 1312.82 | 780 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 32x32 | 1 | 910 ns | 0 | 1125.27 | 910 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 32x32 | 1 | 830 ns | 0 | 1233.73 | 830 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 32x32 | 1 | 1.54 us | 1 | 664.94 | 1.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 32x32 | 1 | 1.17 us | 1 | 875.21 | 1.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 32x32 | 1 | 1.19 us | 1 | 860.50 | 1.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 32x32 | 1 | 1.11 us | 1 | 922.52 | 1.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 32x32 | 1 | 1.29 us | 1 | 793.80 | 1.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 32x32 | 1 | 1.18 us | 1 | 867.80 | 1.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 32x32 | 1 | 5.14 us | 5 | 199.22 | 5.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.70 us | 1 | 602.35 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 32x32 | 1 | 57.99 us | 56 | 17.66 | 57.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.71 us | 1 | 598.83 | 1.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.61 ms | 2549 | 0.39 | 2.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 4.15 us | 4 | 246.75 | 4.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 4.01 us | 3 | 255.36 | 4.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 32x32 | 1 | 3.96 us | 3 | 258.52 | 3.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 32x32 | 1 | 4.19 us | 4 | 244.39 | 4.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 32x32 | 1 | 4.04 us | 3 | 253.47 | 4.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 32x32 | 1 | 438.62 us | 428 | 2.33 | 438.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 3.50 us | 3 | 292.57 | 3.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.84 us | 2 | 360.56 | 2.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.64 us | 2 | 387.88 | 2.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 32x32 | 1 | 3.03 us | 2 | 337.95 | 3.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 32x32 | 1 | 3.05 us | 2 | 335.74 | 3.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 32x32 | 1 | 3.67 us | 3 | 279.02 | 3.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 3.39 us | 3 | 302.06 | 3.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.74 us | 2 | 373.72 | 2.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.69 us | 2 | 380.67 | 2.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 32x32 | 1 | 3.07 us | 2 | 333.55 | 3.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 32x32 | 1 | 3.03 us | 2 | 337.95 | 3.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.92 us | 2 | 350.68 | 2.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.71 us | 2 | 377.86 | 2.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.78 us | 2 | 368.35 | 2.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.66 us | 2 | 384.96 | 2.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.90 us | 2 | 353.10 | 2.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.92 us | 2 | 350.68 | 2.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 32x32 | 1 | 33.53 us | 32 | 30.54 | 33.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 24.80 us | 24 | 41.29 | 24.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 25.33 us | 24 | 40.43 | 25.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 32x32 | 1 | 25.33 us | 24 | 40.42 | 25.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 32x32 | 1 | 26.32 us | 25 | 38.90 | 26.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 32x32 | 1 | 26.59 us | 25 | 38.51 | 26.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 32x32 | 1 | 270.20 us | 263 | 3.79 | 270.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 25.68 us | 25 | 39.88 | 25.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 25.80 us | 25 | 39.69 | 25.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 32x32 | 1 | 25.78 us | 25 | 39.72 | 25.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 32x32 | 1 | 27.88 us | 27 | 36.73 | 27.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 32x32 | 1 | 27.62 us | 26 | 37.07 | 27.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 32x32 | 1 | 1.02 us | 0 | 1003.92 | 1.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 32x32 | 1 | 560 ns | 0 | 1828.57 | 560 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RG24 | Native | n/a | 32x32 | 1 | 14.22 us | 13 | 72.01 | 14.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGB3 | Native | n/a | 32x32 | 1 | 13.40 us | 13 | 76.42 | 13.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGR3 | Native | n/a | 32x32 | 1 | 13.53 us | 13 | 75.68 | 13.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BG24 | Native | n/a | 32x32 | 1 | 13.80 us | 13 | 74.20 | 13.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | RGBA | Native | n/a | 32x32 | 1 | 13.59 us | 13 | 75.35 | 13.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | RGGB | BGRA | Native | n/a | 32x32 | 1 | 13.76 us | 13 | 74.42 | 13.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 32x32 | 1 | 600 ns | 0 | 1706.67 | 600 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 32x32 | 1 | 480 ns | 0 | 2133.33 | 480 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RG24 | Native | n/a | 32x32 | 1 | 13.83 us | 13 | 74.04 | 13.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGB3 | Native | n/a | 32x32 | 1 | 13.17 us | 12 | 77.75 | 13.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGR3 | Native | n/a | 32x32 | 1 | 13.40 us | 13 | 76.42 | 13.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BG24 | Native | n/a | 32x32 | 1 | 13.83 us | 13 | 74.04 | 13.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | RGBA | Native | n/a | 32x32 | 1 | 14.06 us | 13 | 72.83 | 14.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | BGGR | BGRA | Native | n/a | 32x32 | 1 | 13.25 us | 12 | 77.28 | 13.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 32x32 | 1 | 560 ns | 0 | 1828.57 | 560 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 32x32 | 1 | 500 ns | 0 | 2048.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RG24 | Native | n/a | 32x32 | 1 | 13.58 us | 13 | 75.41 | 13.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGB3 | Native | n/a | 32x32 | 1 | 13.67 us | 13 | 74.91 | 13.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGR3 | Native | n/a | 32x32 | 1 | 13.74 us | 13 | 74.53 | 13.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BG24 | Native | n/a | 32x32 | 1 | 13.70 us | 13 | 74.74 | 13.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | RGBA | Native | n/a | 32x32 | 1 | 14.00 us | 13 | 73.14 | 14.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GBRG | BGRA | Native | n/a | 32x32 | 1 | 12.97 us | 12 | 78.95 | 12.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 32x32 | 1 | 600 ns | 0 | 1706.67 | 600 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RG24 | Native | n/a | 32x32 | 1 | 14.10 us | 13 | 72.62 | 14.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGB3 | Native | n/a | 32x32 | 1 | 13.38 us | 13 | 76.53 | 13.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGR3 | Native | n/a | 32x32 | 1 | 13.42 us | 13 | 76.30 | 13.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BG24 | Native | n/a | 32x32 | 1 | 13.59 us | 13 | 75.35 | 13.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | RGBA | Native | n/a | 32x32 | 1 | 13.51 us | 13 | 75.80 | 13.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| bayer_demosaic_to_rgb | 3x3 Bayer neighborhood-average demosaic | GRBG | BGRA | Native | n/a | 32x32 | 1 | 13.20 us | 12 | 77.58 | 13.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 32x32 | 1 | 3.43 us | 3 | 298.54 | 3.43 us | 16 B | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 32x32 | 1 | 3.05 us | 2 | 335.74 | 3.05 us | 16 B | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
