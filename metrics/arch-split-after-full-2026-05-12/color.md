# Eidos color Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 880.06 us | 0 | 2356.19 | 8.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 882.69 us | 0 | 2349.19 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 889.89 us | 0 | 2330.17 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 887.89 us | 0 | 2335.43 | 8.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 794.23 us | 0 | 2610.84 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 836.63 us | 0 | 2478.51 | 8.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 854.80 us | 0 | 2425.84 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 812.13 us | 0 | 2553.30 | 8.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 875.37 us | 0 | 2368.84 | 8.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 862.49 us | 0 | 2404.20 | 8.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 822.30 us | 0 | 2521.70 | 8.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 856.66 us | 0 | 2420.56 | 8.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.86 | 35.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.29 | 34.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.18 | 34.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 601.94 | 34.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.92 | 35.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.81 | 34.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.02 | 34.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.85 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 593.55 | 34.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.43 | 34.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.49 | 34.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.91 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 79.48 us | 0 | 26088.60 | 794.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 73.39 us | 0 | 28254.15 | 733.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.12 ms | 1 | 976.83 | 21.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.14 ms | 1 | 969.84 | 21.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 874.01 | 23.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 868.88 | 23.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 852.16 | 24.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 849.45 | 24.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 835.22 | 24.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.46 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 718.42 us | 0 | 2886.35 | 7.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 709.24 us | 0 | 2923.71 | 7.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 716.90 us | 0 | 2892.46 | 7.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 742.17 us | 0 | 2793.96 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 721.31 us | 0 | 2874.77 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 735.29 us | 0 | 2820.10 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.42 | 19.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1070.44 | 19.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.95 ms | 0 | 1063.64 | 19.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1067.88 | 19.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.29 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.59 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1733.49 | 11.96 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.19 ms | 0 | 1735.39 | 11.95 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1733.61 | 11.96 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1733.90 | 11.96 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1723.53 | 12.03 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.22 ms | 0 | 1702.73 | 12.18 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 393.06 | 52.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.64 | 52.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.50 | 52.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.57 | 52.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.36 ms | 3 | 281.75 | 73.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.01 | 72.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.27 ms | 1 | 915.02 | 22.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 928.09 | 22.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 928.97 | 22.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 927.80 | 22.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 758.07 | 27.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 747.79 | 27.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 953.54 us | 0 | 2174.64 | 9.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 926.88 us | 0 | 2237.18 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 955.13 us | 0 | 2171.02 | 9.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 924.39 us | 0 | 2243.22 | 9.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 925.61 us | 0 | 2240.26 | 9.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 923.25 us | 0 | 2245.98 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1829.22 | 11.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1713.68 | 12.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1837.96 | 11.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1827.90 | 11.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1489.87 | 13.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1493.86 | 13.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 648.00 | 32.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.61 | 30.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.75 | 32.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.25 ms | 1 | 637.29 | 32.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.66 | 75.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.14 ms | 3 | 290.23 | 71.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.76 | 72.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.28 ms | 3 | 284.67 | 72.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 281.99 | 73.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.32 ms | 3 | 283.20 | 73.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.65 ms | 3 | 270.88 | 76.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.61 | 78.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.46 ms | 3 | 277.86 | 74.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.78 ms | 3 | 266.67 | 77.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.42 | 62.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.20 ms | 2 | 334.18 | 62.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.10 | 66.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.64 ms | 3 | 312.11 | 66.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.94 ms | 2 | 348.90 | 59.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.96 ms | 2 | 347.66 | 59.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.48 ms | 3 | 319.91 | 64.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 385.82 | 53.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.34 ms | 3 | 327.21 | 63.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.79 | 57.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.66 ms | 2 | 366.37 | 56.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.57 ms | 2 | 372.57 | 55.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.57 ms | 1 | 807.86 | 25.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 823.30 | 25.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.30 | 49.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.91 ms | 2 | 422.34 | 49.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.69 ms | 2 | 364.71 | 56.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.18 ms | 1 | 952.63 | 21.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.30 | 48.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.99 | 24.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.64 | 44.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.64 | 45.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 444.61 | 46.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.17 | 45.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 457.01 | 45.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 433.64 | 47.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.17 | 48.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.33 | 48.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.97 | 48.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.79 ms | 2 | 432.45 | 47.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.23 | 71.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.12 ms | 3 | 291.19 | 71.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.21 ms | 3 | 287.41 | 72.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.23 ms | 3 | 286.91 | 72.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.48 | 68.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.07 ms | 3 | 293.46 | 70.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.99 ms | 3 | 259.52 | 79.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.71 ms | 3 | 268.96 | 77.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.89 ms | 3 | 262.87 | 78.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.79 ms | 3 | 266.16 | 77.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.69 ms | 3 | 309.78 | 66.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.63 ms | 3 | 312.98 | 66.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.64 ms | 3 | 312.48 | 66.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.68 ms | 3 | 310.20 | 66.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.67 ms | 3 | 310.75 | 66.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.38 ms | 3 | 325.18 | 63.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.14 | 72.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 296.93 | 69.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.63 ms | 3 | 271.77 | 76.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.18 | 69.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 59.60 us | 0 | 34791.95 | 596.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 60.20 us | 0 | 34447.47 | 601.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.43 | 39.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.40 | 34.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.15 | 40.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.40 | 33.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.55 | 39.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 606.32 | 34.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.92 | 38.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.01 | 33.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.05 | 39.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.33 | 35.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.02 | 39.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 573.34 | 36.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 51.51 us | 0 | 40259.39 | 515.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 56.12 us | 0 | 36948.08 | 561.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.42 | 38.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.43 | 34.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.46 | 39.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.37 | 34.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 521.89 | 39.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.61 | 34.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.53 | 39.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.12 | 33.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 520.01 | 39.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.24 | 36.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.09 | 39.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.16 | 35.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 53.95 us | 0 | 38432.03 | 539.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 52.31 us | 0 | 39642.12 | 523.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 494.61 | 41.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.65 ms | 1 | 567.91 | 36.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.74 | 40.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 573.15 | 36.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 512.43 | 40.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.35 | 35.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.30 | 39.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.91 | 35.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.12 | 41.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 556.16 | 37.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.19 ms | 2 | 494.82 | 41.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.54 | 38.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 53.60 us | 0 | 38688.73 | 535.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 51.78 us | 0 | 40044.80 | 517.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.36 ms | 2 | 475.63 | 43.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.82 ms | 1 | 542.12 | 38.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 479.41 | 43.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 559.58 | 37.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 467.28 | 44.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 558.07 | 37.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.58 | 43.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 570.25 | 36.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.63 | 44.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.21 | 39.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.43 ms | 2 | 468.38 | 44.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.80 | 38.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.59 | 54.34 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.82 | 52.92 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 879.70 us | 0 | 2357.17 | 8.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 906.47 us | 0 | 2287.54 | 9.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 884.25 us | 0 | 2345.05 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 879.79 us | 0 | 2356.94 | 8.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 794.02 us | 0 | 2611.51 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 815.69 us | 0 | 2542.14 | 8.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 789.13 us | 0 | 2627.69 | 7.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 793.76 us | 0 | 2612.37 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 852.68 us | 0 | 2431.86 | 8.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 859.42 us | 0 | 2412.80 | 8.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 820.73 us | 0 | 2526.54 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 842.75 us | 0 | 2460.53 | 8.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 600.02 | 34.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.91 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.54 | 34.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.91 | 36.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.53 | 35.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.51 | 34.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.68 | 36.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.31 | 36.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.94 | 34.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 596.75 | 34.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.13 | 34.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.08 | 35.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 78.49 us | 0 | 26418.99 | 784.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 80.04 us | 0 | 25907.69 | 800.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1004.23 | 20.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 ms | 1 | 993.63 | 20.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 829.49 | 25.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 856.44 | 24.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 851.77 | 24.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.46 ms | 1 | 842.09 | 24.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.94 | 23.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 865.95 | 23.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 740.82 us | 0 | 2799.08 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 738.17 us | 0 | 2809.11 | 7.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 725.32 us | 0 | 2858.86 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 731.40 us | 0 | 2835.11 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 724.89 us | 0 | 2860.56 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 726.81 us | 0 | 2853.00 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.03 ms | 0 | 1022.41 | 20.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.17 ms | 1 | 956.85 | 21.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1048.92 | 19.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1043.66 | 19.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 881.20 | 23.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 835.05 | 24.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1207.45 | 17.17 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1188.38 | 17.45 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.26 | 17.16 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1192.06 | 17.40 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1204.04 | 17.22 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1203.61 | 17.23 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.69 | 51.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.97 | 52.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.59 | 51.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.44 | 51.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.85 | 72.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.40 | 72.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 899.92 | 23.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.25 ms | 1 | 921.98 | 22.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.25 ms | 1 | 920.88 | 22.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.29 ms | 1 | 903.75 | 22.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.70 ms | 1 | 766.99 | 27.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 756.64 | 27.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 966.03 us | 0 | 2146.52 | 9.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 951.30 us | 0 | 2179.76 | 9.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 955.73 us | 0 | 2169.65 | 9.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 952.80 us | 0 | 2176.31 | 9.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 924.51 us | 0 | 2242.93 | 9.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 928.49 us | 0 | 2233.31 | 9.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1796.72 | 11.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1801.96 | 11.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1850.14 | 11.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1806.57 | 11.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1444.86 | 14.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.39 ms | 0 | 1491.20 | 13.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.17 | 31.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.04 ms | 1 | 681.16 | 30.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.09 ms | 1 | 671.48 | 30.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.05 ms | 1 | 679.76 | 30.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 15.29 ms | 7 | 135.59 | 152.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 15.41 ms | 7 | 134.53 | 154.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 15.20 ms | 7 | 136.45 | 151.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 15.17 ms | 7 | 136.68 | 151.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 15.58 ms | 7 | 133.06 | 155.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 15.20 ms | 7 | 136.45 | 151.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 14.68 ms | 7 | 141.22 | 146.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 15.78 ms | 7 | 131.41 | 157.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 14.91 ms | 7 | 139.08 | 149.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 16.12 ms | 7 | 128.65 | 161.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 14.42 ms | 6 | 143.76 | 144.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 14.45 ms | 6 | 143.50 | 144.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 14.80 ms | 7 | 140.06 | 148.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 14.70 ms | 7 | 141.02 | 147.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 14.77 ms | 7 | 140.40 | 147.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 14.70 ms | 7 | 141.06 | 147.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 14.28 ms | 6 | 145.24 | 142.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 15.04 ms | 7 | 137.87 | 150.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 14.56 ms | 7 | 142.44 | 145.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 14.94 ms | 7 | 138.79 | 149.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.05 | 56.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.70 ms | 2 | 363.89 | 56.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 837.90 | 24.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.51 ms | 1 | 826.51 | 25.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.65 | 48.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.57 | 48.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.67 ms | 2 | 365.54 | 56.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.14 ms | 1 | 968.70 | 21.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.46 | 48.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.45 | 24.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.30 ms | 5 | 168.63 | 122.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.58 ms | 6 | 164.83 | 125.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.38 ms | 5 | 167.44 | 123.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.43 ms | 5 | 166.83 | 124.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.35 ms | 5 | 167.88 | 123.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.46 ms | 6 | 166.46 | 124.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 12.25 ms | 5 | 169.27 | 122.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 12.48 ms | 6 | 166.18 | 124.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 12.25 ms | 5 | 169.22 | 122.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 12.49 ms | 6 | 166.05 | 124.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 281.99 | 73.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.49 | 73.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.83 ms | 3 | 264.67 | 78.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 7.51 ms | 3 | 276.18 | 75.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.64 ms | 3 | 271.51 | 76.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.58 ms | 3 | 273.63 | 75.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.36 | 84.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.56 | 85.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 8.39 ms | 4 | 247.23 | 83.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 8.59 ms | 4 | 241.33 | 85.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 22.69 ms | 10 | 91.37 | 226.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 22.67 ms | 10 | 91.46 | 226.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 22.88 ms | 11 | 90.62 | 228.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 22.88 ms | 11 | 90.65 | 228.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 22.64 ms | 10 | 91.59 | 226.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 22.58 ms | 10 | 91.84 | 225.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 24.56 ms | 11 | 84.43 | 245.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 24.10 ms | 11 | 86.03 | 241.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 24.45 ms | 11 | 84.80 | 244.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 24.39 ms | 11 | 85.03 | 243.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 53.51 us | 0 | 38750.91 | 535.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 63.72 us | 0 | 32541.35 | 637.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.24 | 39.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 606.83 | 34.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.15 | 39.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 598.15 | 34.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.90 | 39.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 608.15 | 34.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 528.48 | 39.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.58 | 34.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.21 | 40.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.26 | 35.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.26 | 39.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.70 ms | 1 | 560.13 | 37.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 51.71 us | 0 | 40102.11 | 517.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 65.53 us | 0 | 31643.04 | 655.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.83 | 38.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.52 | 34.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.00 | 38.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.89 | 34.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.13 | 39.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.39 | 33.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.45 | 39.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 607.18 | 34.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.35 | 39.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 570.89 | 36.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.85 | 40.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 570.25 | 36.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 58.02 us | 0 | 35738.78 | 580.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 90.19 us | 0 | 22992.74 | 901.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.62 | 41.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.68 ms | 1 | 563.73 | 36.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.05 ms | 1 | 511.43 | 40.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.17 | 36.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.92 | 39.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.82 | 36.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.18 | 40.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 569.36 | 36.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.23 ms | 2 | 490.57 | 42.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.81 ms | 1 | 543.58 | 38.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 488.20 | 42.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 525.89 | 39.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 52.09 us | 0 | 39807.26 | 520.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 69.31 us | 0 | 29916.90 | 693.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.50 | 42.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 540.71 | 38.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.49 | 44.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 556.82 | 37.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.21 | 43.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 561.50 | 36.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 482.53 | 42.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.43 | 36.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.79 | 44.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.38 | 39.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.38 ms | 2 | 473.00 | 43.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 535.09 | 38.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.04 | 52.89 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.04 | 52.89 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 894.47 us | 0 | 2318.24 | 8.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 891.53 us | 0 | 2325.88 | 8.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 918.60 us | 0 | 2257.36 | 9.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 885.58 us | 0 | 2341.52 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 812.12 us | 0 | 2553.32 | 8.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 820.05 us | 0 | 2528.63 | 8.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 793.96 us | 0 | 2611.73 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 787.47 us | 0 | 2633.23 | 7.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 888.22 us | 0 | 2334.56 | 8.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 855.70 us | 0 | 2423.28 | 8.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 821.10 us | 0 | 2525.40 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 853.17 us | 0 | 2430.47 | 8.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 593.69 | 34.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.04 | 35.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 558.44 | 37.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 572.01 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.61 | 34.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.95 | 36.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.74 | 34.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.50 | 34.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 595.72 | 34.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.13 | 36.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.60 ms | 1 | 575.85 | 36.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.72 | 34.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 73.27 us | 0 | 28302.35 | 732.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 75.54 us | 0 | 27451.08 | 755.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1006.88 | 20.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1010.02 | 20.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 823.20 | 25.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 834.92 | 24.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 840.28 | 24.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 859.85 | 24.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 839.16 | 24.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 837.75 | 24.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.84 us | 0 | 2845.06 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 709.76 us | 0 | 2921.54 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 708.58 us | 0 | 2926.42 | 7.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 736.02 us | 0 | 2817.31 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 725.70 us | 0 | 2857.39 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 753.75 us | 0 | 2751.05 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1146.53 | 18.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1125.72 | 18.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1146.88 | 18.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1145.41 | 18.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 899.66 | 23.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.32 ms | 1 | 893.73 | 23.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1853.99 | 11.18 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1851.68 | 11.20 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1839.94 | 11.27 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1845.27 | 11.24 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1856.30 | 11.17 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1826.04 | 11.36 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.32 | 52.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.46 | 51.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.23 ms | 2 | 396.39 | 52.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.51 | 51.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.96 | 74.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.07 | 72.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 925.64 | 22.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.27 ms | 1 | 913.32 | 22.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 925.50 | 22.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 927.89 | 22.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 755.51 | 27.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.76 ms | 1 | 751.86 | 27.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 900.68 | 23.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 869.43 | 23.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 932.42 | 22.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 934.12 | 22.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.29 ms | 1 | 905.07 | 22.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 926.89 | 22.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1840.19 | 11.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1852.46 | 11.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1851.47 | 11.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1845.40 | 11.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.41 ms | 0 | 1469.79 | 14.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1446.48 | 14.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.58 | 29.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 717.84 | 28.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 708.36 | 29.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.03 ms | 1 | 685.48 | 30.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.94 ms | 2 | 348.82 | 59.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.92 ms | 2 | 350.50 | 59.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.01 ms | 2 | 344.76 | 60.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.87 ms | 2 | 353.18 | 58.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.97 | 58.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.77 ms | 2 | 359.39 | 57.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.22 ms | 2 | 333.43 | 62.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 353.86 | 58.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.22 ms | 2 | 333.54 | 62.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.87 ms | 2 | 353.21 | 58.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.83 | 41.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.09 | 40.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.64 | 41.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 501.98 | 41.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.28 ms | 2 | 484.02 | 42.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.24 ms | 2 | 489.58 | 42.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 512.99 | 40.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.59 | 41.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.71 | 40.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 536.39 | 38.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.71 ms | 2 | 363.10 | 57.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.64 ms | 2 | 367.58 | 56.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.59 ms | 1 | 801.48 | 25.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.55 ms | 1 | 813.91 | 25.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 425.81 | 48.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.85 ms | 2 | 427.69 | 48.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.70 ms | 2 | 364.03 | 56.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 935.04 | 22.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.08 ms | 2 | 408.45 | 50.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 828.62 | 25.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.23 ms | 2 | 489.76 | 42.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.21 ms | 2 | 492.88 | 42.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 486.70 | 42.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 497.91 | 41.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 477.54 | 43.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.82 | 45.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.44 | 45.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.36 | 44.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.92 | 44.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.65 | 45.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.15 ms | 2 | 336.94 | 61.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.14 ms | 2 | 337.99 | 61.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.10 ms | 2 | 339.90 | 61.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.15 ms | 2 | 337.28 | 61.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.28 ms | 3 | 330.04 | 62.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.41 ms | 3 | 323.45 | 64.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.14 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.12 | 72.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.35 ms | 3 | 282.29 | 73.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.61 | 73.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.90 ms | 2 | 422.83 | 49.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.82 | 49.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.09 | 48.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.75 ms | 2 | 436.62 | 47.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 450.50 | 46.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.73 ms | 2 | 438.54 | 47.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.34 ms | 2 | 388.42 | 53.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 380.12 | 54.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.18 ms | 2 | 400.55 | 51.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.61 | 54.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 55.37 us | 0 | 37448.53 | 553.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 54.09 us | 0 | 38339.65 | 540.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.23 | 40.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.70 | 34.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 4.12 ms | 1 | 503.21 | 41.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.29 | 33.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.43 | 38.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.70 | 34.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 531.18 | 39.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.69 | 34.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.98 | 39.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.63 | 35.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.16 | 39.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.37 | 36.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 53.24 us | 0 | 38946.70 | 532.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 61.12 us | 0 | 33928.92 | 611.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.83 | 38.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 610.95 | 33.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.91 ms | 1 | 530.39 | 39.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.40 | 35.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 525.18 | 39.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.43 | 33.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.06 | 39.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 591.93 | 35.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.85 | 39.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.62 | 36.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.97 | 41.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.68 ms | 1 | 563.83 | 36.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 67.69 us | 0 | 30632.87 | 676.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 54.90 us | 0 | 37769.80 | 549.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 506.11 | 40.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.78 ms | 1 | 548.14 | 37.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.26 | 40.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 573.29 | 36.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.52 | 40.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.36 | 35.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.12 | 40.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 579.48 | 35.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.96 | 41.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 534.25 | 38.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.94 | 42.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 539.14 | 38.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 62.64 us | 0 | 33102.92 | 626.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 52.09 us | 0 | 39805.73 | 520.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.59 | 44.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 557.25 | 37.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 481.97 | 43.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 556.58 | 37.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 482.73 | 42.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.74 | 36.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 480.78 | 43.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.65 ms | 1 | 567.99 | 36.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 471.91 | 43.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.67 | 39.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.38 | 43.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.63 | 38.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.15 | 53.15 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 388.93 | 53.32 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 886.85 us | 0 | 2338.18 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 883.77 us | 0 | 2346.31 | 8.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 900.75 us | 0 | 2302.07 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 888.83 us | 0 | 2332.97 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 789.65 us | 0 | 2625.98 | 7.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 799.28 us | 0 | 2594.33 | 7.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 792.50 us | 0 | 2616.52 | 7.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 792.24 us | 0 | 2617.39 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 872.20 us | 0 | 2377.43 | 8.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 859.27 us | 0 | 2413.22 | 8.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 844.38 us | 0 | 2455.76 | 8.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 846.56 us | 0 | 2449.45 | 8.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.14 | 34.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.56 | 34.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.07 | 34.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 588.02 | 35.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 578.32 | 35.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.04 | 34.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 586.34 | 35.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.08 | 35.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.95 | 34.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.09 | 34.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.70 | 35.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 577.06 | 35.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 78.19 us | 0 | 26521.71 | 781.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 82.43 us | 0 | 25157.11 | 824.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.05 ms | 0 | 1012.39 | 20.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1008.89 | 20.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 877.57 | 23.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.75 | 24.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.45 ms | 1 | 844.95 | 24.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 832.26 | 24.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.47 ms | 1 | 838.36 | 24.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 850.12 | 24.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 720.51 us | 0 | 2877.97 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 737.33 us | 0 | 2812.31 | 7.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 713.03 us | 0 | 2908.17 | 7.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 714.72 us | 0 | 2901.28 | 7.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 744.24 us | 0 | 2786.19 | 7.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.29 us | 0 | 2847.21 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.64 ms | 1 | 784.01 | 26.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 776.00 | 26.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.66 ms | 1 | 778.98 | 26.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.65 ms | 1 | 781.68 | 26.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 706.36 | 29.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.96 | 29.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.01 ms | 0 | 1034.12 | 20.05 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.98 ms | 0 | 1046.13 | 19.82 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1073.00 | 19.33 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.94 ms | 0 | 1066.55 | 19.44 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.02 ms | 0 | 1024.80 | 20.23 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 987.37 | 21.00 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.89 | 53.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.88 | 52.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.73 | 52.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.25 ms | 2 | 394.86 | 52.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 286.02 | 72.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.24 ms | 3 | 286.46 | 72.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.80 ms | 1 | 739.60 | 28.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 752.81 | 27.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.75 ms | 1 | 754.70 | 27.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 749.59 | 27.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.56 | 32.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 3.21 ms | 1 | 645.64 | 32.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 919.52 us | 0 | 2255.08 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 895.95 us | 0 | 2314.42 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 887.60 us | 0 | 2336.18 | 8.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 914.47 us | 0 | 2267.55 | 9.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 922.53 us | 0 | 2247.72 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 923.06 us | 0 | 2246.44 | 9.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1832.64 | 11.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1852.69 | 11.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1829.11 | 11.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1850.91 | 11.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.43 ms | 0 | 1453.29 | 14.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.42 ms | 0 | 1460.16 | 14.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 713.52 | 29.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 712.12 | 29.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.19 | 29.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.12 | 29.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.51 ms | 3 | 318.43 | 65.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.52 ms | 3 | 318.13 | 65.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.46 ms | 3 | 321.08 | 64.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.61 ms | 3 | 313.51 | 66.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 356.96 | 58.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.06 ms | 2 | 341.95 | 60.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.51 ms | 3 | 318.58 | 65.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.33 ms | 3 | 327.52 | 63.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.03 | 66.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.69 | 68.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.00 | 38.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 526.21 | 39.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.55 | 42.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.64 | 42.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.57 | 40.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.04 ms | 1 | 513.26 | 40.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.49 | 38.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 561.80 | 36.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.49 | 39.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 3.77 ms | 1 | 549.96 | 37.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.34 | 55.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.60 ms | 2 | 370.05 | 56.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.57 ms | 1 | 806.40 | 25.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.60 ms | 1 | 797.50 | 26.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.69 | 48.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.19 | 48.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.92 ms | 2 | 349.99 | 59.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.18 ms | 1 | 952.85 | 21.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.82 ms | 2 | 430.07 | 48.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 823.30 | 25.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.83 | 41.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.59 | 42.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 486.84 | 42.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.13 | 42.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.47 | 43.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.41 | 45.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.58 ms | 2 | 452.29 | 45.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.98 | 44.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 445.73 | 46.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 481.21 | 43.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.77 ms | 3 | 306.51 | 67.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.88 ms | 3 | 301.42 | 68.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.83 | 70.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.95 ms | 3 | 298.15 | 69.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.11 ms | 3 | 291.81 | 71.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.06 ms | 3 | 293.64 | 70.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.44 ms | 3 | 278.61 | 74.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.62 ms | 3 | 272.06 | 76.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.41 ms | 3 | 279.79 | 74.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.66 ms | 3 | 270.84 | 76.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 442.34 | 46.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.67 ms | 2 | 443.58 | 46.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.76 ms | 2 | 435.61 | 47.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.66 ms | 2 | 444.59 | 46.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.55 | 45.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.69 ms | 2 | 442.02 | 46.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.10 ms | 2 | 406.87 | 50.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.50 ms | 2 | 377.36 | 54.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.12 ms | 2 | 405.12 | 51.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.37 | 53.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 52.82 us | 0 | 39255.63 | 528.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 64.32 us | 0 | 32239.81 | 643.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 517.00 | 40.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.16 | 33.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.38 | 39.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.60 | 33.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.66 | 38.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.79 | 33.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 536.04 | 38.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.25 | 33.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.53 | 39.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.81 | 35.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.11 | 39.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 558.85 | 37.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 66.96 us | 0 | 30969.13 | 669.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 65.52 us | 0 | 31649.32 | 655.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.26 | 38.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.20 | 34.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.41 | 40.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.74 | 35.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.68 | 40.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.14 | 34.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.08 | 39.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.56 | 33.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.78 | 39.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.68 ms | 1 | 564.22 | 36.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.99 | 39.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.07 | 35.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 59.92 us | 0 | 34603.83 | 599.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 65.37 us | 0 | 31721.94 | 653.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 511.10 | 40.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 569.91 | 36.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.15 ms | 2 | 499.35 | 41.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 558.49 | 37.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.15 ms | 2 | 499.24 | 41.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.69 | 35.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.45 | 39.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.18 | 35.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.40 | 41.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 542.05 | 38.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.36 ms | 2 | 475.36 | 43.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.38 | 38.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 55.92 us | 0 | 37083.53 | 559.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 60.45 us | 0 | 34303.30 | 604.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 480.47 | 43.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 556.26 | 37.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.36 | 43.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 555.28 | 37.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 479.56 | 43.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 561.71 | 36.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 482.15 | 43.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.67 ms | 1 | 564.35 | 36.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.37 ms | 2 | 473.97 | 43.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.39 | 39.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.24 | 44.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.83 ms | 1 | 541.34 | 38.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.80 | 53.06 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.35 | 52.85 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 921.03 us | 0 | 2251.40 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 922.24 us | 0 | 2248.43 | 9.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 941.48 us | 0 | 2202.48 | 9.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 934.29 us | 0 | 2219.43 | 9.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 810.18 us | 0 | 2559.43 | 8.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 814.52 us | 0 | 2545.80 | 8.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 817.78 us | 0 | 2535.66 | 8.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 791.66 us | 0 | 2619.29 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 868.33 us | 0 | 2388.03 | 8.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 914.75 us | 0 | 2266.85 | 9.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 866.68 us | 0 | 2392.58 | 8.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 851.53 us | 0 | 2435.14 | 8.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.06 | 34.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.20 | 34.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.64 | 35.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 579.39 | 35.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.14 | 35.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 593.44 | 34.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.56 | 34.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 569.78 | 36.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 573.65 | 36.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 594.98 | 34.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.59 | 35.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 597.32 | 34.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 73.53 us | 0 | 28198.82 | 735.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 83.75 us | 0 | 24760.88 | 837.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.10 ms | 1 | 986.83 | 21.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.07 ms | 1 | 999.46 | 20.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 869.98 | 23.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 869.69 | 23.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.74 | 24.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 849.30 | 24.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 863.97 | 24.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 866.84 | 23.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 709.33 us | 0 | 2923.32 | 7.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 747.73 us | 0 | 2773.19 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 709.61 us | 0 | 2922.19 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 741.37 us | 0 | 2796.97 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 787.86 us | 0 | 2631.94 | 7.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 724.08 us | 0 | 2863.77 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1141.60 | 18.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.84 ms | 0 | 1127.52 | 18.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1152.96 | 17.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1154.69 | 17.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 888.20 | 23.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.37 ms | 1 | 873.46 | 23.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1884.68 | 11.00 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1859.01 | 11.15 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.14 ms | 0 | 1815.35 | 11.42 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1865.36 | 11.12 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1864.24 | 11.12 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1868.04 | 11.10 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.27 | 52.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.22 | 53.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.50 | 52.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.42 ms | 2 | 382.88 | 54.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.26 ms | 3 | 285.56 | 72.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.29 ms | 3 | 284.32 | 72.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.22 ms | 1 | 932.58 | 22.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 930.61 | 22.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 931.05 | 22.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.26 ms | 1 | 916.33 | 22.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.70 ms | 1 | 767.91 | 27.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.67 ms | 1 | 775.77 | 26.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 896.25 us | 0 | 2313.64 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 894.55 us | 0 | 2318.05 | 8.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 892.64 us | 0 | 2322.99 | 8.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 910.99 us | 0 | 2276.21 | 9.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 896.31 us | 0 | 2313.50 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 917.83 us | 0 | 2259.24 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1842.75 | 11.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1842.75 | 11.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.15 ms | 0 | 1800.21 | 11.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1845.24 | 11.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1478.77 | 14.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.45 ms | 0 | 1432.25 | 14.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.97 ms | 1 | 699.28 | 29.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.11 | 29.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 712.82 | 29.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 717.08 | 28.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.24 ms | 3 | 332.26 | 62.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.36 ms | 3 | 326.05 | 63.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 330.99 | 62.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.22 | 62.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.62 | 58.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.10 ms | 2 | 339.79 | 61.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.26 ms | 3 | 331.34 | 62.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.32 ms | 3 | 327.89 | 63.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.39 ms | 3 | 324.28 | 63.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.83 ms | 3 | 303.69 | 68.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 487.67 | 42.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.28 | 41.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.59 | 44.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.40 ms | 2 | 471.56 | 43.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.62 ms | 2 | 448.72 | 46.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 452.00 | 45.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 507.15 | 40.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.71 | 42.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 503.98 | 41.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.23 ms | 2 | 490.48 | 42.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.28 | 56.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.70 | 57.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.56 ms | 1 | 809.08 | 25.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 833.57 | 24.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.89 ms | 2 | 424.44 | 48.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.99 ms | 2 | 415.65 | 49.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.70 ms | 2 | 363.84 | 56.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 966.10 | 21.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.92 ms | 2 | 421.07 | 49.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 820.39 | 25.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.62 | 42.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.37 | 41.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.19 | 41.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.26 ms | 2 | 486.65 | 42.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 481.72 | 43.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.55 | 45.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.75 | 44.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.45 ms | 2 | 465.89 | 44.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.57 ms | 2 | 453.45 | 45.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.52 ms | 2 | 458.33 | 45.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.99 | 70.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.42 | 68.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.90 ms | 3 | 300.48 | 69.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.72 | 69.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.16 | 70.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.00 ms | 3 | 296.12 | 70.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.47 ms | 3 | 277.59 | 74.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.35 | 79.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.59 ms | 3 | 273.14 | 75.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.80 ms | 3 | 265.92 | 77.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.99 | 48.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.87 ms | 2 | 426.01 | 48.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.80 ms | 2 | 431.79 | 48.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.86 ms | 2 | 427.00 | 48.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.72 ms | 2 | 439.08 | 47.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 424.55 | 48.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 397.94 | 52.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.37 ms | 2 | 386.18 | 53.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.33 ms | 2 | 389.16 | 53.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.43 ms | 2 | 381.77 | 54.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 51.75 us | 0 | 40068.02 | 517.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 53.82 us | 0 | 38529.14 | 538.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.47 | 39.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 607.12 | 34.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.73 | 39.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.56 | 34.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.90 ms | 1 | 532.30 | 38.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.93 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.64 | 38.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.30 | 34.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 4.01 ms | 1 | 516.98 | 40.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.04 | 35.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.23 | 39.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 570.46 | 36.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 51.82 us | 0 | 40012.35 | 518.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 55.54 us | 0 | 37334.58 | 555.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.96 | 38.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 601.03 | 34.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.34 | 38.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 608.36 | 34.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.69 | 39.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.42 ms | 1 | 606.97 | 34.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.05 | 39.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.84 | 35.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.81 | 40.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.64 ms | 1 | 569.88 | 36.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.61 | 39.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.66 ms | 1 | 565.91 | 36.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 56.65 us | 0 | 36604.35 | 566.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 57.68 us | 0 | 35952.56 | 576.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.00 | 40.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 478.10 | 43.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.27 ms | 2 | 485.66 | 42.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.74 ms | 1 | 554.25 | 37.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.75 | 40.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.94 | 35.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.39 | 39.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.60 | 35.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 508.84 | 40.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 555.41 | 37.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.22 ms | 2 | 491.01 | 42.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.84 ms | 1 | 539.94 | 38.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 60.30 us | 0 | 34388.63 | 603.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 55.06 us | 0 | 37657.31 | 550.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 480.60 | 43.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.80 ms | 1 | 546.37 | 37.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.31 ms | 2 | 480.88 | 43.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.73 ms | 1 | 556.35 | 37.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 477.45 | 43.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.62 | 36.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.30 ms | 2 | 482.32 | 42.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.00 | 36.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.44 | 43.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.60 | 40.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 472.08 | 43.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 526.56 | 39.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.43 | 53.11 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.30 ms | 2 | 391.06 | 53.03 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 920.87 us | 0 | 2251.79 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 896.06 us | 0 | 2314.14 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 903.10 us | 0 | 2296.09 | 9.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 902.06 us | 0 | 2298.73 | 9.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 831.33 us | 0 | 2494.33 | 8.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 812.03 us | 0 | 2553.61 | 8.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 803.36 us | 0 | 2581.16 | 8.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 805.73 us | 0 | 2573.58 | 8.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 888.62 us | 0 | 2333.52 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 862.36 us | 0 | 2404.57 | 8.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 833.90 us | 0 | 2486.64 | 8.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 839.18 us | 0 | 2470.97 | 8.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.99 | 34.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.36 | 34.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 596.81 | 34.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.31 | 35.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.59 ms | 1 | 578.02 | 35.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 593.67 | 34.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.75 | 35.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 594.56 | 34.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.54 ms | 1 | 585.50 | 35.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.58 ms | 1 | 578.62 | 35.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 591.38 | 35.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.47 ms | 1 | 598.18 | 34.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 78.67 us | 0 | 26359.88 | 786.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 77.65 us | 0 | 26703.41 | 776.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.08 ms | 1 | 996.37 | 20.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.15 ms | 1 | 964.03 | 21.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 829.61 | 24.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.39 ms | 1 | 868.77 | 23.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.43 ms | 1 | 854.91 | 24.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 851.04 | 24.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.53 ms | 1 | 818.07 | 25.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.42 ms | 1 | 857.97 | 24.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 712.49 us | 0 | 2910.36 | 7.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 751.68 us | 0 | 2758.61 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 735.71 us | 0 | 2818.50 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 738.51 us | 0 | 2807.83 | 7.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 791.83 us | 0 | 2618.76 | 7.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 722.75 us | 0 | 2869.05 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1148.28 | 18.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1153.47 | 17.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.80 ms | 0 | 1149.89 | 18.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.82 ms | 0 | 1141.33 | 18.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.93 | 23.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.31 ms | 1 | 899.12 | 23.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1856.72 | 11.17 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1863.61 | 11.13 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1873.24 | 11.07 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1856.97 | 11.17 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1870.50 | 11.09 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1869.68 | 11.09 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.84 | 51.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.87 | 51.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.32 ms | 2 | 389.54 | 53.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.82 | 51.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.34 ms | 3 | 282.37 | 73.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.38 ms | 3 | 280.88 | 73.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.27 ms | 1 | 913.83 | 22.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.23 ms | 1 | 930.79 | 22.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.24 ms | 1 | 924.42 | 22.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.27 ms | 1 | 914.26 | 22.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.69 ms | 1 | 770.52 | 26.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.68 ms | 1 | 774.05 | 26.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 886.91 us | 0 | 2338.00 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 901.08 us | 0 | 2301.23 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 890.39 us | 0 | 2328.87 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 900.20 us | 0 | 2303.49 | 9.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 942.33 us | 0 | 2200.50 | 9.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 923.64 us | 0 | 2245.02 | 9.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.13 ms | 0 | 1828.83 | 11.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1783.60 | 11.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1773.91 | 11.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.20 ms | 0 | 1726.73 | 12.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1480.68 | 14.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.40 ms | 0 | 1484.81 | 13.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 718.17 | 28.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 712.01 | 29.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.92 | 29.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.78 | 29.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 333.04 | 62.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.29 ms | 3 | 329.76 | 62.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.36 ms | 3 | 326.16 | 63.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.44 ms | 3 | 322.05 | 64.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.01 ms | 2 | 345.07 | 60.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.12 ms | 2 | 338.57 | 61.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.46 ms | 3 | 321.15 | 64.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.45 ms | 3 | 321.31 | 64.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.30 ms | 3 | 329.01 | 63.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 6.81 ms | 3 | 304.68 | 68.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.44 ms | 2 | 466.52 | 44.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.65 | 45.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.71 | 40.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.23 | 40.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.49 | 42.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.33 ms | 2 | 478.61 | 43.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.72 | 45.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 3.82 ms | 1 | 542.31 | 38.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.54 ms | 2 | 456.94 | 45.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.31 | 38.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.24 | 56.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.72 ms | 2 | 362.30 | 57.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.52 ms | 1 | 821.33 | 25.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.48 ms | 1 | 836.84 | 24.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.01 | 48.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.19 | 48.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.64 | 58.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.13 ms | 1 | 973.73 | 21.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.83 ms | 2 | 429.36 | 48.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.58 ms | 1 | 805.04 | 25.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.38 | 40.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.87 | 40.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.13 ms | 1 | 502.21 | 41.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 488.46 | 42.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 480.25 | 43.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 463.32 | 44.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.59 ms | 2 | 451.97 | 45.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.78 | 44.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.60 ms | 2 | 450.81 | 46.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.58 ms | 2 | 452.94 | 45.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.84 ms | 3 | 303.03 | 68.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.91 ms | 3 | 299.91 | 69.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.90 | 70.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.98 ms | 3 | 297.05 | 69.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 297.85 | 69.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.19 ms | 3 | 288.22 | 71.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.75 ms | 3 | 267.51 | 77.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.64 ms | 3 | 271.49 | 76.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.64 ms | 3 | 271.48 | 76.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.90 ms | 3 | 262.62 | 78.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.89 | 49.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.02 ms | 2 | 412.80 | 50.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 405.78 | 51.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.15 ms | 2 | 402.26 | 51.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.97 ms | 2 | 417.21 | 49.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.96 ms | 2 | 417.91 | 49.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 391.90 | 52.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.56 ms | 2 | 373.04 | 55.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.36 ms | 2 | 386.90 | 53.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.49 ms | 2 | 378.02 | 54.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 56.22 us | 0 | 36884.33 | 562.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 53.00 us | 0 | 39126.74 | 529.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.05 | 39.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.96 | 34.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.49 | 39.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 608.87 | 34.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 528.42 | 39.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 603.56 | 34.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.32 | 38.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.56 | 33.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.27 | 39.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.32 | 35.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 524.19 | 39.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.54 | 36.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 56.86 us | 0 | 36467.24 | 568.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 54.71 us | 0 | 37899.59 | 547.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 535.00 | 38.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.68 | 33.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.88 ms | 1 | 533.91 | 38.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 599.51 | 34.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.16 | 40.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 610.32 | 33.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.70 | 40.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.64 | 34.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.41 | 39.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.67 ms | 1 | 564.45 | 36.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 515.19 | 40.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 589.89 | 35.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 60.93 us | 0 | 34033.05 | 609.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 57.04 us | 0 | 36351.52 | 570.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.10 ms | 1 | 505.43 | 41.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.65 ms | 1 | 568.00 | 36.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.08 ms | 1 | 507.75 | 40.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.68 ms | 1 | 563.24 | 36.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.96 ms | 1 | 523.48 | 39.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.40 | 35.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.99 ms | 1 | 519.54 | 39.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.48 | 35.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.06 ms | 1 | 510.20 | 40.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.74 ms | 1 | 554.17 | 37.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.24 ms | 2 | 488.67 | 42.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.76 | 38.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 79.16 us | 0 | 26194.72 | 791.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 53.95 us | 0 | 38432.03 | 539.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.35 ms | 2 | 476.64 | 43.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.78 ms | 1 | 548.52 | 37.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 469.70 | 44.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.76 ms | 1 | 551.51 | 37.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 470.07 | 44.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.66 ms | 1 | 566.36 | 36.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.29 ms | 2 | 483.02 | 42.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.63 ms | 1 | 571.98 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.39 ms | 2 | 471.83 | 43.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 520.93 | 39.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.49 ms | 2 | 461.40 | 44.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.87 ms | 1 | 535.29 | 38.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.38 ms | 2 | 385.57 | 53.78 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.31 ms | 2 | 390.70 | 53.07 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 10 | 878.14 us | 0 | 2361.36 | 8.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 10 | 885.67 us | 0 | 2341.27 | 8.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 10 | 927.49 us | 0 | 2235.72 | 9.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 10 | 890.20 us | 0 | 2329.36 | 8.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 10 | 793.59 us | 0 | 2612.93 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 10 | 793.75 us | 0 | 2612.40 | 7.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 10 | 789.85 us | 0 | 2625.30 | 7.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 10 | 811.30 us | 0 | 2555.89 | 8.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 10 | 858.21 us | 0 | 2416.20 | 8.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 10 | 869.40 us | 0 | 2385.08 | 8.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 10 | 825.86 us | 0 | 2510.83 | 8.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 10 | 816.34 us | 0 | 2540.11 | 8.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.03 | 35.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.73 | 35.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 10 | 3.50 ms | 1 | 592.05 | 35.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 10 | 3.49 ms | 1 | 593.38 | 34.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 10 | 3.48 ms | 1 | 596.42 | 34.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.04 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 10 | 3.57 ms | 1 | 581.49 | 35.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.26 | 36.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 10 | 3.60 ms | 1 | 576.61 | 35.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 10 | 3.44 ms | 1 | 602.83 | 34.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 10 | 3.46 ms | 1 | 598.52 | 34.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.94 | 35.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 73.23 us | 0 | 28316.26 | 732.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 78.99 us | 0 | 26251.42 | 789.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.11 ms | 1 | 984.83 | 21.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 ms | 0 | 1006.60 | 20.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.80 | 24.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 865.56 | 23.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.44 ms | 1 | 848.66 | 24.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.41 ms | 1 | 860.30 | 24.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.50 ms | 1 | 830.81 | 24.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 862.48 | 24.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 743.57 us | 0 | 2788.72 | 7.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 729.05 us | 0 | 2844.26 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 716.48 us | 0 | 2894.16 | 7.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 710.23 us | 0 | 2919.63 | 7.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 780.84 us | 0 | 2655.61 | 7.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 745.73 us | 0 | 2780.63 | 7.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.91 ms | 0 | 1085.15 | 19.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.97 ms | 0 | 1050.92 | 19.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1074.51 | 19.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.93 ms | 0 | 1076.58 | 19.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.40 ms | 1 | 864.06 | 24.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.36 ms | 1 | 880.40 | 23.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1690.50 | 12.27 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.23 ms | 0 | 1691.32 | 12.26 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.27 ms | 0 | 1631.18 | 12.71 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.26 ms | 0 | 1644.22 | 12.61 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1716.83 | 12.08 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.21 ms | 0 | 1709.76 | 12.13 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 398.66 | 52.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.37 | 51.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.20 ms | 2 | 399.03 | 51.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.21 ms | 2 | 398.31 | 52.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 7.27 ms | 3 | 285.41 | 72.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.25 ms | 3 | 285.84 | 72.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 2.38 ms | 1 | 871.53 | 23.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 2.30 ms | 1 | 900.40 | 23.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.34 ms | 1 | 884.73 | 23.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.33 ms | 1 | 890.99 | 23.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.74 ms | 1 | 758.12 | 27.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.77 ms | 1 | 748.57 | 27.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 920.57 us | 0 | 2252.52 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 882.54 us | 0 | 2349.59 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 882.91 us | 0 | 2348.58 | 8.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 889.02 us | 0 | 2332.45 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 979.58 us | 0 | 2116.82 | 9.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 941.85 us | 0 | 2201.62 | 9.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1849.91 | 11.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.18 ms | 0 | 1750.58 | 11.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1864.99 | 11.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.16 ms | 0 | 1784.24 | 11.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 10 | 1.47 ms | 0 | 1408.49 | 14.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 10 | 1.44 ms | 0 | 1443.22 | 14.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 712.20 | 29.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.89 ms | 1 | 716.53 | 28.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 2.91 ms | 1 | 713.22 | 29.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.72 | 29.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 309.16 | 67.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.53 ms | 3 | 317.66 | 65.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.53 ms | 3 | 317.59 | 65.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.61 ms | 3 | 313.53 | 66.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.06 ms | 2 | 342.27 | 60.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.49 ms | 3 | 319.36 | 64.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 6.71 ms | 3 | 308.92 | 67.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 6.60 ms | 3 | 314.18 | 66.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 6.62 ms | 3 | 313.47 | 66.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.96 | 70.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.25 ms | 2 | 487.48 | 42.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.18 ms | 2 | 495.54 | 41.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 463.02 | 44.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.56 ms | 2 | 454.36 | 45.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.50 | 49.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.03 ms | 2 | 411.94 | 50.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.11 ms | 1 | 504.63 | 41.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.93 ms | 2 | 420.60 | 49.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.24 ms | 2 | 488.73 | 42.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.70 ms | 2 | 441.45 | 46.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.28 | 56.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.63 ms | 2 | 368.59 | 56.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 832.62 | 24.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 832.60 | 24.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.18 | 48.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.98 ms | 2 | 416.64 | 49.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.69 ms | 2 | 364.19 | 56.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 2.14 ms | 1 | 969.43 | 21.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.02 ms | 2 | 413.43 | 50.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 2.49 ms | 1 | 832.40 | 24.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.49 | 40.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.80 | 41.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 501.31 | 41.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.18 | 41.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.32 ms | 2 | 480.17 | 43.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 464.27 | 44.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.93 | 44.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 4.47 ms | 2 | 463.39 | 44.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.62 | 44.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 4.50 ms | 2 | 460.67 | 45.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 6.86 ms | 3 | 302.17 | 68.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 6.85 ms | 3 | 302.78 | 68.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 6.96 ms | 3 | 298.08 | 69.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 6.99 ms | 3 | 296.72 | 69.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.92 ms | 3 | 299.71 | 69.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 7.01 ms | 3 | 295.61 | 70.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 7.48 ms | 3 | 277.13 | 74.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 7.70 ms | 3 | 269.36 | 76.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 7.37 ms | 3 | 281.35 | 73.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 7.60 ms | 3 | 272.79 | 76.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 4.84 ms | 2 | 428.26 | 48.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 4.88 ms | 2 | 425.29 | 48.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 433.49 | 47.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 4.78 ms | 2 | 433.46 | 47.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 4.65 ms | 2 | 446.19 | 46.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.04 ms | 2 | 411.40 | 50.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 10 | 5.29 ms | 2 | 392.19 | 52.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 10 | 5.40 ms | 2 | 384.23 | 53.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.61 | 52.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 10 | 5.46 ms | 2 | 379.56 | 54.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 10 | 54.61 us | 0 | 37972.46 | 546.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 10 | 57.26 us | 0 | 36212.50 | 572.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.66 | 39.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 608.99 | 34.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.73 | 39.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 10 | 3.45 ms | 1 | 600.79 | 34.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.88 | 38.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 610.94 | 33.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 536.54 | 38.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.60 | 34.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.98 ms | 1 | 521.64 | 39.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 587.92 | 35.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 509.14 | 40.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 561.77 | 36.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 10 | 59.32 us | 0 | 34954.99 | 593.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 10 | 68.38 us | 0 | 30322.88 | 683.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.85 ms | 1 | 538.24 | 38.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 10 | 3.41 ms | 1 | 607.98 | 34.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.71 | 38.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 10 | 3.39 ms | 1 | 611.52 | 33.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 525.73 | 39.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 10 | 3.43 ms | 1 | 605.00 | 34.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.82 | 39.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 10 | 3.40 ms | 1 | 609.26 | 34.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 4.03 ms | 1 | 514.54 | 40.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 561.99 | 36.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.94 | 40.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 10 | 3.55 ms | 1 | 584.50 | 35.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 10 | 63.26 us | 0 | 32779.01 | 632.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 10 | 78.45 us | 0 | 26432.12 | 784.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 4.16 ms | 2 | 498.95 | 41.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 10 | 3.61 ms | 1 | 574.39 | 36.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.14 ms | 1 | 500.82 | 41.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.67 ms | 1 | 565.09 | 36.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.95 ms | 1 | 524.39 | 39.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.53 ms | 1 | 586.69 | 35.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 4.02 ms | 1 | 516.14 | 40.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 10 | 3.52 ms | 1 | 588.33 | 35.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 4.07 ms | 1 | 510.02 | 40.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 10 | 3.76 ms | 1 | 551.69 | 37.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 4.20 ms | 2 | 493.71 | 42.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 10 | 3.86 ms | 1 | 537.51 | 38.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 10 | 55.84 us | 0 | 37132.01 | 558.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 10 | 59.90 us | 0 | 34617.12 | 599.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 4.28 ms | 2 | 484.48 | 42.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 10 | 3.72 ms | 1 | 556.89 | 37.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 4.48 ms | 2 | 462.88 | 44.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 10 | 3.74 ms | 1 | 554.10 | 37.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 4.34 ms | 2 | 478.08 | 43.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 10 | 3.62 ms | 1 | 572.35 | 36.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 4.37 ms | 2 | 474.42 | 43.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 10 | 3.69 ms | 1 | 562.64 | 36.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.53 ms | 2 | 457.79 | 45.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 10 | 4.00 ms | 1 | 518.60 | 39.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 4.41 ms | 2 | 469.91 | 44.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 532.41 | 38.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.48 ms | 2 | 378.59 | 54.77 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 10 | 5.28 ms | 2 | 392.70 | 52.80 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
