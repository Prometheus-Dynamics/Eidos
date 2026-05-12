# Eidos color Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 3 | 922.61 us | 0 | 2247.55 | 2.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 3 | 893.14 us | 0 | 2321.70 | 2.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 3 | 915.27 us | 0 | 2265.56 | 2.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 3 | 910.12 us | 0 | 2278.37 | 2.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 3 | 841.82 us | 0 | 2463.23 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 3 | 815.29 us | 0 | 2543.40 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 3 | 817.10 us | 0 | 2537.76 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 3 | 826.23 us | 0 | 2509.71 | 2.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 3 | 875.25 us | 0 | 2369.16 | 2.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 3 | 859.18 us | 0 | 2413.47 | 2.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 3 | 902.27 us | 0 | 2298.19 | 2.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 3 | 862.82 us | 0 | 2403.28 | 2.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.49 ms | 1 | 593.73 | 10.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.48 ms | 1 | 595.88 | 10.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 3 | 3.49 ms | 1 | 593.57 | 10.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 3 | 3.57 ms | 1 | 580.57 | 10.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 3 | 3.56 ms | 1 | 581.72 | 10.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 3 | 3.53 ms | 1 | 587.96 | 10.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.45 ms | 1 | 601.10 | 10.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.45 ms | 1 | 600.79 | 10.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 3 | 3.42 ms | 1 | 606.04 | 10.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 3 | 3.42 ms | 1 | 606.14 | 10.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 3 | 3.60 ms | 1 | 575.48 | 10.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 3 | 3.49 ms | 1 | 594.81 | 10.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 80.69 us | 0 | 25697.08 | 242.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 80.09 us | 0 | 25891.52 | 240.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.04 ms | 0 | 1014.20 | 6.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 2.04 ms | 0 | 1018.80 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.43 ms | 1 | 854.41 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.35 ms | 1 | 881.47 | 7.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.41 ms | 1 | 858.95 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.52 ms | 1 | 823.92 | 7.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.52 ms | 1 | 821.37 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.42 ms | 1 | 857.47 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 748.83 us | 0 | 2769.12 | 2.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 744.84 us | 0 | 2783.94 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 738.10 us | 0 | 2809.36 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 730.90 us | 0 | 2837.07 | 2.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 734.51 us | 0 | 2823.12 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 727.92 us | 0 | 2848.68 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.91 ms | 0 | 1085.34 | 5.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.84 ms | 0 | 1127.42 | 5.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.97 ms | 0 | 1050.45 | 5.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.90 ms | 0 | 1092.66 | 5.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.69 ms | 1 | 770.81 | 8.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.69 ms | 1 | 769.72 | 8.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.24 ms | 0 | 1667.02 | 3.73 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.25 ms | 0 | 1663.37 | 3.74 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.25 ms | 0 | 1663.92 | 3.74 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.27 ms | 0 | 1637.86 | 3.80 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 1.29 ms | 0 | 1609.84 | 3.86 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 1.29 ms | 0 | 1612.39 | 3.86 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.21 ms | 2 | 398.11 | 15.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.18 ms | 2 | 400.04 | 15.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 5.16 ms | 2 | 401.66 | 15.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 5.23 ms | 2 | 396.15 | 15.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 7.37 ms | 3 | 281.37 | 22.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 7.26 ms | 3 | 285.57 | 21.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.30 ms | 1 | 901.14 | 6.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.23 ms | 1 | 930.84 | 6.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.25 ms | 1 | 923.35 | 6.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.29 ms | 1 | 905.38 | 6.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.79 ms | 1 | 742.12 | 8.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.82 ms | 1 | 735.73 | 8.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 738.04 us | 0 | 2809.62 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 732.63 us | 0 | 2830.34 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 715.98 us | 0 | 2896.19 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 706.72 us | 0 | 2934.13 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 707.00 us | 0 | 2932.97 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 707.46 us | 0 | 2931.05 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.13 ms | 0 | 1828.61 | 3.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.12 ms | 0 | 1848.15 | 3.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.12 ms | 0 | 1855.13 | 3.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.14 ms | 0 | 1818.92 | 3.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 3 | 1.47 ms | 0 | 1410.56 | 4.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 3 | 1.55 ms | 0 | 1342.03 | 4.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 3.03 ms | 1 | 684.14 | 9.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 3.10 ms | 1 | 669.50 | 9.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 3.21 ms | 1 | 646.20 | 9.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 3.07 ms | 1 | 676.00 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 8.34 ms | 4 | 248.66 | 25.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 7.45 ms | 3 | 278.47 | 22.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 7.40 ms | 3 | 280.21 | 22.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 7.56 ms | 3 | 274.37 | 22.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 7.39 ms | 3 | 280.70 | 22.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 7.50 ms | 3 | 276.32 | 22.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 7.79 ms | 3 | 266.32 | 23.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 7.50 ms | 3 | 276.50 | 22.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 7.55 ms | 3 | 274.58 | 22.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 7.80 ms | 3 | 265.99 | 23.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 6.19 ms | 2 | 334.98 | 18.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 6.21 ms | 2 | 333.89 | 18.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 6.37 ms | 3 | 325.67 | 19.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 6.57 ms | 3 | 315.45 | 19.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 5.47 ms | 2 | 378.76 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 5.65 ms | 2 | 366.89 | 16.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 6.43 ms | 3 | 322.45 | 19.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 5.20 ms | 2 | 398.85 | 15.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 6.04 ms | 2 | 343.59 | 18.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 5.50 ms | 2 | 377.02 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.84 ms | 2 | 355.15 | 17.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.43 ms | 2 | 381.93 | 16.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.55 ms | 1 | 814.61 | 7.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.71 ms | 1 | 765.04 | 8.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 5.07 ms | 2 | 409.15 | 15.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 4.94 ms | 2 | 419.79 | 14.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 5.96 ms | 2 | 347.74 | 17.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 2.15 ms | 1 | 964.92 | 6.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 4.92 ms | 2 | 421.29 | 14.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 2.53 ms | 1 | 819.79 | 7.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 4.54 ms | 2 | 456.24 | 13.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 4.52 ms | 2 | 458.61 | 13.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 4.46 ms | 2 | 465.40 | 13.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 4.56 ms | 2 | 455.17 | 13.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 4.79 ms | 2 | 432.73 | 14.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.35 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 4.71 ms | 2 | 440.72 | 14.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 4.90 ms | 2 | 423.26 | 14.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 4.69 ms | 2 | 441.75 | 14.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 4.87 ms | 2 | 426.10 | 14.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 8.59 ms | 4 | 241.49 | 25.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 8.75 ms | 4 | 236.86 | 26.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 8.61 ms | 4 | 240.84 | 25.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 8.75 ms | 4 | 236.95 | 26.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 8.12 ms | 3 | 255.44 | 24.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 8.11 ms | 3 | 255.60 | 24.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 7.96 ms | 3 | 260.54 | 23.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 7.64 ms | 3 | 271.29 | 22.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 7.97 ms | 3 | 260.26 | 23.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 7.80 ms | 3 | 265.68 | 23.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 7.26 ms | 3 | 285.78 | 21.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 6.77 ms | 3 | 306.14 | 20.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 6.96 ms | 3 | 297.81 | 20.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 7.03 ms | 3 | 294.88 | 21.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 5.66 ms | 2 | 366.27 | 16.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 5.54 ms | 2 | 374.09 | 16.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 6.58 ms | 3 | 315.33 | 19.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 5.72 ms | 2 | 362.37 | 17.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 6.61 ms | 3 | 313.93 | 19.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 5.68 ms | 2 | 364.89 | 17.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 3 | 52.20 us | 0 | 39724.14 | 156.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 3 | 85.41 us | 0 | 24277.05 | 256.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.15 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.05 ms | 1 | 511.49 | 12.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.42 | 14.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.08 ms | 1 | 508.58 | 12.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.73 ms | 2 | 438.75 | 14.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.23 ms | 2 | 489.84 | 12.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.74 ms | 2 | 437.66 | 14.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.33 ms | 2 | 479.41 | 12.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 4.94 ms | 2 | 420.02 | 14.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 4.30 ms | 2 | 482.22 | 12.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 5.04 ms | 2 | 411.69 | 15.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 4.51 ms | 2 | 460.22 | 13.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 3 | 57.20 us | 0 | 36253.65 | 171.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 3 | 58.39 us | 0 | 35514.75 | 175.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 4.71 ms | 2 | 439.90 | 14.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 4.28 ms | 2 | 484.72 | 12.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.92 ms | 2 | 421.61 | 14.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.17 ms | 2 | 497.00 | 12.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.83 ms | 2 | 429.45 | 14.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.06 ms | 1 | 510.21 | 12.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.00 | 14.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.05 ms | 1 | 511.44 | 12.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 5.06 ms | 2 | 409.70 | 15.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 461.43 | 13.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 4.97 ms | 2 | 417.06 | 14.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 4.48 ms | 2 | 462.62 | 13.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 3 | 69.71 us | 0 | 29744.38 | 209.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 3 | 70.31 us | 0 | 29493.51 | 210.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 4.90 ms | 2 | 423.30 | 14.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 4.62 ms | 2 | 449.14 | 13.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 5.12 ms | 2 | 404.62 | 15.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 462.00 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.78 ms | 2 | 434.16 | 14.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.38 ms | 2 | 473.60 | 13.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.77 ms | 2 | 434.81 | 14.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.34 ms | 2 | 478.03 | 13.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 5.17 ms | 2 | 401.34 | 15.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 4.71 ms | 2 | 439.96 | 14.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.37 ms | 2 | 386.38 | 16.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.12 ms | 2 | 405.15 | 15.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 3 | 63.14 us | 0 | 32839.22 | 189.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 3 | 52.01 us | 0 | 39869.26 | 156.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.87 ms | 2 | 426.09 | 14.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.15 ms | 2 | 499.20 | 12.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.99 ms | 2 | 415.79 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.41 ms | 2 | 470.08 | 13.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 5.09 ms | 2 | 407.47 | 15.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.64 ms | 2 | 446.72 | 13.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 429.76 | 14.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 5.88 ms | 2 | 352.35 | 17.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 5.31 ms | 2 | 390.22 | 15.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 4.92 ms | 2 | 421.73 | 14.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.47 ms | 2 | 378.91 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.02 ms | 2 | 413.47 | 15.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.93 ms | 2 | 420.60 | 14.79 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 3 | 4.95 ms | 2 | 419.30 | 14.84 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 3 | 880.86 us | 0 | 2354.06 | 2.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 3 | 877.96 us | 0 | 2361.84 | 2.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 3 | 911.88 us | 0 | 2274.00 | 2.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 3 | 880.07 us | 0 | 2356.17 | 2.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 3 | 833.04 us | 0 | 2489.19 | 2.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 3 | 833.66 us | 0 | 2487.33 | 2.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 3 | 815.19 us | 0 | 2543.69 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 3 | 854.09 us | 0 | 2427.85 | 2.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 3 | 846.24 us | 0 | 2450.37 | 2.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 3 | 881.32 us | 0 | 2352.83 | 2.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 3 | 824.12 us | 0 | 2516.14 | 2.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 3 | 843.87 us | 0 | 2457.24 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.44 ms | 1 | 603.47 | 10.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 604.56 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 3 | 3.46 ms | 1 | 598.84 | 10.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 3 | 3.44 ms | 1 | 602.61 | 10.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 3 | 3.53 ms | 1 | 586.93 | 10.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 604.52 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.47 ms | 1 | 596.75 | 10.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 603.69 | 10.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 3 | 3.57 ms | 1 | 581.50 | 10.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 3 | 3.50 ms | 1 | 591.87 | 10.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 604.30 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 604.73 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 79.89 us | 0 | 25955.36 | 239.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 86.52 us | 0 | 23967.54 | 259.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.04 ms | 0 | 1017.33 | 6.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 2.11 ms | 1 | 983.71 | 6.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.38 ms | 1 | 872.34 | 7.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.38 ms | 1 | 871.74 | 7.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.45 ms | 1 | 847.77 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.49 ms | 1 | 831.74 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.38 ms | 1 | 869.54 | 7.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.39 ms | 1 | 869.25 | 7.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 741.99 us | 0 | 2794.64 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 699.65 us | 0 | 2963.78 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 717.56 us | 0 | 2889.78 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 715.84 us | 0 | 2896.74 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 731.73 us | 0 | 2833.85 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 769.70 us | 0 | 2694.03 | 2.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.86 ms | 0 | 1117.69 | 5.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.86 ms | 0 | 1116.20 | 5.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.87 ms | 0 | 1109.69 | 5.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.87 ms | 0 | 1107.14 | 5.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.67 ms | 1 | 777.21 | 8.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.67 ms | 1 | 777.02 | 8.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.59 ms | 0 | 1308.21 | 4.76 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.65 ms | 0 | 1260.08 | 4.94 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.59 ms | 0 | 1305.00 | 4.77 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.58 ms | 0 | 1308.92 | 4.75 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 1.59 ms | 0 | 1301.91 | 4.78 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 1.59 ms | 0 | 1303.78 | 4.77 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.15 ms | 2 | 402.90 | 15.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.39 ms | 2 | 384.83 | 16.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 5.19 ms | 2 | 399.36 | 15.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 5.18 ms | 2 | 400.59 | 15.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 7.25 ms | 3 | 286.09 | 21.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 7.48 ms | 3 | 277.17 | 22.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.24 ms | 1 | 925.18 | 6.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.26 ms | 1 | 917.73 | 6.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.24 ms | 1 | 926.24 | 6.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.24 ms | 1 | 927.62 | 6.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.71 ms | 1 | 764.09 | 8.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.72 ms | 1 | 761.99 | 8.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 719.98 us | 0 | 2880.07 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 746.04 us | 0 | 2779.48 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 712.76 us | 0 | 2909.24 | 2.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 709.71 us | 0 | 2921.77 | 2.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 708.21 us | 0 | 2927.95 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 710.09 us | 0 | 2920.21 | 2.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.12 ms | 0 | 1846.54 | 3.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.13 ms | 0 | 1840.11 | 3.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.13 ms | 0 | 1830.54 | 3.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.12 ms | 0 | 1848.52 | 3.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 3 | 1.44 ms | 0 | 1441.73 | 4.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 3 | 1.44 ms | 0 | 1442.98 | 4.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 3.01 ms | 1 | 688.50 | 9.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 3.02 ms | 1 | 687.10 | 9.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 3.02 ms | 1 | 685.84 | 9.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 3.01 ms | 1 | 688.67 | 9.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 15.30 ms | 7 | 135.54 | 45.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 15.18 ms | 7 | 136.63 | 45.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 15.05 ms | 7 | 137.78 | 45.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 14.98 ms | 7 | 138.39 | 44.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 14.38 ms | 6 | 144.24 | 43.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 14.89 ms | 7 | 139.28 | 44.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 14.74 ms | 7 | 140.65 | 44.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 16.00 ms | 7 | 129.62 | 47.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 14.90 ms | 7 | 139.20 | 44.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 16.37 ms | 7 | 126.66 | 49.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 14.19 ms | 6 | 146.13 | 42.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 14.21 ms | 6 | 145.94 | 42.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 14.68 ms | 7 | 141.29 | 44.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 14.62 ms | 7 | 141.81 | 43.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 14.48 ms | 6 | 143.24 | 43.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 14.49 ms | 6 | 143.12 | 43.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 14.45 ms | 6 | 143.53 | 43.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 14.98 ms | 7 | 138.43 | 44.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 14.38 ms | 6 | 144.16 | 43.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 15.02 ms | 7 | 138.05 | 45.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.30 ms | 2 | 391.01 | 15.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.28 ms | 2 | 392.99 | 15.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.49 ms | 1 | 833.01 | 7.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.57 ms | 1 | 806.13 | 7.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 5.02 ms | 2 | 412.67 | 15.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.29 | 14.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 5.88 ms | 2 | 352.51 | 17.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 2.11 ms | 1 | 983.08 | 6.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.17 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 2.43 ms | 1 | 851.74 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 12.35 ms | 5 | 167.85 | 37.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 12.13 ms | 5 | 170.95 | 36.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 12.23 ms | 5 | 169.54 | 36.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 12.22 ms | 5 | 169.73 | 36.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 12.48 ms | 6 | 166.13 | 37.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 12.61 ms | 6 | 164.48 | 37.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 12.27 ms | 5 | 169.02 | 36.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 12.29 ms | 5 | 168.71 | 36.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 12.34 ms | 5 | 167.97 | 37.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 12.08 ms | 5 | 171.61 | 36.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 8.85 ms | 4 | 234.28 | 26.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 8.93 ms | 4 | 232.24 | 26.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 8.97 ms | 4 | 231.08 | 26.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 8.94 ms | 4 | 231.94 | 26.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 8.62 ms | 4 | 240.45 | 25.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 8.63 ms | 4 | 240.31 | 25.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 8.35 ms | 4 | 248.20 | 25.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 8.47 ms | 4 | 244.95 | 25.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 8.32 ms | 4 | 249.11 | 24.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 8.53 ms | 4 | 243.19 | 25.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 24.75 ms | 11 | 83.79 | 74.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 23.00 ms | 11 | 90.17 | 68.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 23.16 ms | 11 | 89.55 | 69.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 23.17 ms | 11 | 89.51 | 69.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 23.96 ms | 11 | 86.53 | 71.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 23.55 ms | 11 | 88.05 | 70.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 23.48 ms | 11 | 88.31 | 70.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 22.78 ms | 10 | 91.03 | 68.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 23.92 ms | 11 | 86.68 | 71.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 23.15 ms | 11 | 89.58 | 69.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 3 | 55.20 us | 0 | 37562.50 | 165.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 3 | 82.70 us | 0 | 25073.46 | 248.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.20 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.04 ms | 1 | 513.34 | 12.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.64 | 14.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.05 ms | 1 | 511.49 | 12.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.66 ms | 2 | 444.76 | 13.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.30 ms | 2 | 482.69 | 12.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.64 | 14.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.16 ms | 2 | 498.17 | 12.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 4.95 ms | 2 | 419.04 | 14.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 4.26 ms | 2 | 486.86 | 12.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 5.05 ms | 2 | 410.82 | 15.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 461.83 | 13.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 3 | 79.17 us | 0 | 26190.42 | 237.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 3 | 78.93 us | 0 | 26272.38 | 236.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 4.80 ms | 2 | 431.80 | 14.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 4.19 ms | 2 | 494.86 | 12.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.74 ms | 2 | 437.91 | 14.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.16 ms | 2 | 498.69 | 12.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 431.36 | 14.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.05 ms | 1 | 511.86 | 12.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.71 | 14.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.10 ms | 1 | 506.08 | 12.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 5.21 ms | 2 | 398.12 | 15.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 4.64 ms | 2 | 447.21 | 13.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 5.05 ms | 2 | 410.75 | 15.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 4.31 ms | 2 | 480.76 | 12.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 3 | 79.48 us | 0 | 26090.57 | 238.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 3 | 78.15 us | 0 | 26534.27 | 234.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 5.18 ms | 2 | 400.64 | 15.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 4.66 ms | 2 | 444.78 | 13.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.89 ms | 2 | 423.68 | 14.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.48 ms | 2 | 462.52 | 13.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 430.76 | 14.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.32 ms | 2 | 480.24 | 12.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.76 ms | 2 | 435.31 | 14.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.17 ms | 2 | 497.32 | 12.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 5.17 ms | 2 | 401.29 | 15.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 4.89 ms | 2 | 424.07 | 14.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.35 ms | 2 | 387.55 | 16.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.25 ms | 2 | 394.95 | 15.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 3 | 76.15 us | 0 | 27229.04 | 228.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 3 | 76.45 us | 0 | 27123.26 | 229.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.93 ms | 2 | 420.97 | 14.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.32 ms | 2 | 480.47 | 12.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.93 ms | 2 | 420.83 | 14.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.23 ms | 2 | 490.50 | 12.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 431.46 | 14.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.71 ms | 2 | 439.93 | 14.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 431.35 | 14.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 4.57 ms | 2 | 453.96 | 13.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 5.39 ms | 2 | 384.53 | 16.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 5.00 ms | 2 | 414.42 | 15.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.69 ms | 2 | 364.23 | 17.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.10 ms | 2 | 406.54 | 15.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.96 ms | 2 | 418.18 | 14.88 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 3 | 5.02 ms | 2 | 412.84 | 15.07 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 3 | 914.50 us | 0 | 2267.47 | 2.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 3 | 920.82 us | 0 | 2251.92 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 3 | 880.46 us | 0 | 2355.15 | 2.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 3 | 900.65 us | 0 | 2302.33 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 3 | 814.02 us | 0 | 2547.37 | 2.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 3 | 823.13 us | 0 | 2519.16 | 2.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 3 | 819.35 us | 0 | 2530.80 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 3 | 813.17 us | 0 | 2550.03 | 2.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 3 | 869.90 us | 0 | 2383.72 | 2.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 3 | 856.04 us | 0 | 2422.31 | 2.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 3 | 817.86 us | 0 | 2535.39 | 2.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | convert_to_luma | BT.601 integer weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 3 | 826.16 us | 0 | 2509.93 | 2.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.52 ms | 1 | 589.63 | 10.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.53 ms | 1 | 586.87 | 10.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | R8 | Native | n/a | 1920x1080 | 3 | 3.43 ms | 1 | 604.81 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGB3 | GREY | Native | n/a | 1920x1080 | 3 | 3.54 ms | 1 | 585.13 | 10.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | R8 | Native | n/a | 1920x1080 | 3 | 3.46 ms | 1 | 599.33 | 10.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGR3 | GREY | Native | n/a | 1920x1080 | 3 | 3.50 ms | 1 | 593.08 | 10.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | R8 | Native | n/a | 1920x1080 | 3 | 3.50 ms | 1 | 593.27 | 10.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BG24 | GREY | Native | n/a | 1920x1080 | 3 | 3.49 ms | 1 | 594.62 | 10.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | R8 | Native | n/a | 1920x1080 | 3 | 3.58 ms | 1 | 578.81 | 10.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | RGBA | GREY | Native | n/a | 1920x1080 | 3 | 3.47 ms | 1 | 598.22 | 10.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | R8 | Native | n/a | 1920x1080 | 3 | 3.48 ms | 1 | 596.06 | 10.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | BGRA | GREY | Native | n/a | 1920x1080 | 3 | 3.59 ms | 1 | 577.18 | 10.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 78.54 us | 0 | 26401.50 | 235.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | NV12 | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 73.78 us | 0 | 28103.65 | 221.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 3 | 2.11 ms | 1 | 984.30 | 6.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | threshold_color | luma-range color mask threshold | YUYV | GREY | DerivedLuma | n/a | 1920x1080 | 3 | 2.04 ms | 0 | 1014.76 | 6.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.45 ms | 1 | 845.18 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.40 ms | 1 | 862.87 | 7.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.41 ms | 1 | 861.00 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.41 ms | 1 | 860.39 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.39 ms | 1 | 865.86 | 7.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | adjust_color | per-channel brightness/contrast adjustment | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.39 ms | 1 | 868.36 | 7.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 739.66 us | 0 | 2803.47 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 746.42 us | 0 | 2778.05 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 749.15 us | 0 | 2767.93 | 2.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 736.47 us | 0 | 2815.58 | 2.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 765.12 us | 0 | 2710.16 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | in_place_channel_swap | in-place RGB/BGR channel-order swap | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 754.16 us | 0 | 2749.55 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.90 ms | 0 | 1089.79 | 5.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.91 ms | 0 | 1084.37 | 5.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.91 ms | 0 | 1085.95 | 5.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.92 ms | 0 | 1082.64 | 5.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.45 ms | 1 | 846.99 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | histogram_color | streamed per-channel 8-bit color histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.45 ms | 1 | 847.73 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 1.29 ms | 0 | 1610.80 | 3.86 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.30 ms | 0 | 1600.90 | 3.89 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.25 ms | 0 | 1662.40 | 3.74 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 1.26 ms | 0 | 1642.41 | 3.79 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 1.24 ms | 0 | 1668.75 | 3.73 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | joint_histogram | streamed 2D joint channel histogram | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 1.24 ms | 0 | 1671.24 | 3.72 ms | 256.00 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.25 ms | 2 | 394.89 | 15.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.19 ms | 2 | 399.33 | 15.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 5.21 ms | 2 | 398.04 | 15.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 5.19 ms | 2 | 399.41 | 15.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 7.61 ms | 3 | 272.61 | 22.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_stats | streamed per-channel mean/stddev/min/max | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 7.24 ms | 3 | 286.35 | 21.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 2.49 ms | 1 | 831.30 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 2.41 ms | 1 | 859.01 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.31 ms | 1 | 895.89 | 6.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.32 ms | 1 | 894.64 | 6.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.77 ms | 1 | 748.81 | 8.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | measure_color_percentiles | streamed exact 8-bit histogram percentiles | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.85 ms | 1 | 727.47 | 8.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 699.68 us | 0 | 2963.66 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 668.91 us | 0 | 3099.95 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 669.09 us | 0 | 3099.14 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 658.51 us | 0 | 3148.94 | 1.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 725.15 us | 0 | 2859.56 | 2.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | apply_mask | mask-gated RGB zeroing | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 697.36 us | 0 | 2973.49 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RG24 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.18 ms | 0 | 1760.90 | 3.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGB3 | BGR3 | Native | n/a | 1920x1080 | 3 | 1.17 ms | 0 | 1774.44 | 3.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGR3 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.18 ms | 0 | 1757.37 | 3.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BG24 | RGB3 | Native | n/a | 1920x1080 | 3 | 1.14 ms | 0 | 1811.47 | 3.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | RGBA | BGRA | Native | n/a | 1920x1080 | 3 | 1.45 ms | 0 | 1427.99 | 4.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | channel_swap | out-of-place RGB/BGR channel-order swap | BGRA | RGBA | Native | n/a | 1920x1080 | 3 | 1.44 ms | 0 | 1442.03 | 4.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.86 ms | 1 | 724.52 | 8.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_premultiply | straight-alpha RGB premultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.87 ms | 1 | 722.14 | 8.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 2.87 ms | 1 | 722.97 | 8.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | alpha_unpremultiply | straight-alpha RGB unpremultiply | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 2.88 ms | 1 | 721.23 | 8.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 6.15 ms | 2 | 336.94 | 18.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 6.17 ms | 2 | 336.29 | 18.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 6.54 ms | 3 | 317.26 | 19.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 6.58 ms | 3 | 315.15 | 19.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 6.49 ms | 3 | 319.27 | 19.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 6.53 ms | 3 | 317.46 | 19.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 6.54 ms | 3 | 317.30 | 19.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 6.83 ms | 3 | 303.48 | 20.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 6.56 ms | 3 | 316.19 | 19.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_hsv | RGB->HSV cylindrical encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 6.80 ms | 3 | 305.07 | 20.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 4.15 ms | 1 | 500.01 | 12.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 4.16 ms | 2 | 498.67 | 12.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 4.61 ms | 2 | 449.93 | 13.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 461.65 | 13.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 4.97 ms | 2 | 416.86 | 14.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 5.11 ms | 2 | 406.19 | 15.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 4.89 ms | 2 | 423.75 | 14.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 4.49 ms | 2 | 461.54 | 13.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 5.07 ms | 2 | 408.92 | 15.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | hsv_to_rgb | HSV->RGB cylindrical fixed-point encoded transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 4.48 ms | 2 | 463.18 | 13.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.30 ms | 2 | 391.18 | 15.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.50 ms | 2 | 376.86 | 16.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 2.66 ms | 1 | 779.12 | 7.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 2.52 ms | 1 | 823.13 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 4.85 ms | 2 | 427.64 | 14.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 5.12 ms | 2 | 405.35 | 15.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 5.70 ms | 2 | 363.63 | 17.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 2.22 ms | 1 | 935.95 | 6.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 5.08 ms | 2 | 408.42 | 15.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_ycbcr | BT.601 fixed-point integer RGB->YCbCr | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 2.47 ms | 1 | 838.65 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 4.34 ms | 2 | 478.13 | 13.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 4.18 ms | 2 | 496.50 | 12.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 4.14 ms | 1 | 501.41 | 12.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 4.30 ms | 2 | 482.62 | 12.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 4.65 ms | 2 | 446.31 | 13.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 4.36 ms | 2 | 475.80 | 13.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 4.47 ms | 2 | 464.35 | 13.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 4.53 ms | 2 | 457.54 | 13.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 4.38 ms | 2 | 473.90 | 13.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | ycbcr_to_rgb | BT.601 fixed-point integer YCbCr->RGB | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 4.43 ms | 2 | 468.12 | 13.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 8.22 ms | 3 | 252.15 | 24.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 8.22 ms | 3 | 252.18 | 24.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 8.28 ms | 3 | 250.45 | 24.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 8.36 ms | 4 | 247.95 | 25.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 8.06 ms | 3 | 257.42 | 24.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 8.18 ms | 3 | 253.57 | 24.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 7.41 ms | 3 | 279.83 | 22.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 7.66 ms | 3 | 270.81 | 22.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 7.34 ms | 3 | 282.53 | 22.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | rgb_to_lab | CIE Lab D65 encoded sRGB transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 7.57 ms | 3 | 274.05 | 22.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RG24 | Native | n/a | 1920x1080 | 3 | 5.61 ms | 2 | 369.67 | 16.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGB3 | RGB3 | Native | n/a | 1920x1080 | 3 | 5.40 ms | 2 | 384.18 | 16.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGR3 | Native | n/a | 1920x1080 | 3 | 5.43 ms | 2 | 381.62 | 16.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BG24 | BG24 | Native | n/a | 1920x1080 | 3 | 5.37 ms | 2 | 385.90 | 16.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RGBA | Native | n/a | 1920x1080 | 3 | 5.22 ms | 2 | 396.88 | 15.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGRA | Native | n/a | 1920x1080 | 3 | 5.32 ms | 2 | 389.88 | 15.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RG24 | RGBA | Native | n/a | 1920x1080 | 3 | 5.18 ms | 2 | 399.93 | 15.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | RGBA | RG24 | Native | n/a | 1920x1080 | 3 | 5.39 ms | 2 | 384.86 | 16.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGR3 | BGRA | Native | n/a | 1920x1080 | 3 | 5.17 ms | 2 | 401.15 | 15.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | lab_to_rgb | CIE Lab D65 encoded sRGB inverse transform | BGRA | BGR3 | Native | n/a | 1920x1080 | 3 | 5.40 ms | 2 | 384.23 | 16.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | R8 | Native | n/a | 1920x1080 | 3 | 56.11 us | 0 | 36955.32 | 168.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | RGGB | GREY | Native | n/a | 1920x1080 | 3 | 52.24 us | 0 | 39696.00 | 156.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.92 ms | 2 | 421.50 | 14.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RG24 | Native | n/a | 1920x1080 | 3 | 4.11 ms | 1 | 505.00 | 12.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.89 ms | 2 | 423.99 | 14.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGB3 | Native | n/a | 1920x1080 | 3 | 4.07 ms | 1 | 510.08 | 12.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.78 ms | 2 | 433.82 | 14.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGR3 | Native | n/a | 1920x1080 | 3 | 4.14 ms | 1 | 500.48 | 12.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.73 ms | 2 | 438.78 | 14.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BG24 | Native | n/a | 1920x1080 | 3 | 4.38 ms | 2 | 473.03 | 13.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 5.11 ms | 2 | 406.15 | 15.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | RGBA | Native | n/a | 1920x1080 | 3 | 4.29 ms | 2 | 483.76 | 12.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 5.09 ms | 2 | 407.50 | 15.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | RGGB | BGRA | Native | n/a | 1920x1080 | 3 | 4.61 ms | 2 | 450.14 | 13.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | R8 | Native | n/a | 1920x1080 | 3 | 75.08 us | 0 | 27618.17 | 225.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | BGGR | GREY | Native | n/a | 1920x1080 | 3 | 78.66 us | 0 | 26362.56 | 235.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 5.04 ms | 2 | 411.14 | 15.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RG24 | Native | n/a | 1920x1080 | 3 | 4.16 ms | 2 | 498.91 | 12.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.72 ms | 2 | 438.96 | 14.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGB3 | Native | n/a | 1920x1080 | 3 | 4.19 ms | 2 | 494.63 | 12.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.83 ms | 2 | 429.46 | 14.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGR3 | Native | n/a | 1920x1080 | 3 | 4.06 ms | 1 | 510.16 | 12.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.82 ms | 2 | 430.35 | 14.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BG24 | Native | n/a | 1920x1080 | 3 | 4.08 ms | 1 | 508.60 | 12.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 5.01 ms | 2 | 413.97 | 15.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | RGBA | Native | n/a | 1920x1080 | 3 | 4.57 ms | 2 | 453.38 | 13.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 5.05 ms | 2 | 410.34 | 15.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | BGGR | BGRA | Native | n/a | 1920x1080 | 3 | 4.31 ms | 2 | 480.93 | 12.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | R8 | Native | n/a | 1920x1080 | 3 | 56.04 us | 0 | 36999.50 | 168.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GBRG | GREY | Native | n/a | 1920x1080 | 3 | 67.48 us | 0 | 30729.10 | 202.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 4.93 ms | 2 | 420.44 | 14.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RG24 | Native | n/a | 1920x1080 | 3 | 4.47 ms | 2 | 463.63 | 13.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.93 ms | 2 | 420.86 | 14.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.57 ms | 2 | 453.44 | 13.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 430.81 | 14.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.15 ms | 2 | 499.39 | 12.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.73 ms | 2 | 438.35 | 14.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BG24 | Native | n/a | 1920x1080 | 3 | 4.15 ms | 1 | 500.10 | 12.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 5.14 ms | 2 | 403.39 | 15.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | RGBA | Native | n/a | 1920x1080 | 3 | 4.68 ms | 2 | 443.07 | 14.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.27 ms | 2 | 393.56 | 15.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GBRG | BGRA | Native | n/a | 1920x1080 | 3 | 5.14 ms | 2 | 403.43 | 15.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | R8 | Native | n/a | 1920x1080 | 3 | 54.29 us | 0 | 38194.88 | 162.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_to_luma | raw Bayer plane copy to luma | GRBG | GREY | Native | n/a | 1920x1080 | 3 | 63.07 us | 0 | 32879.32 | 189.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.72 ms | 2 | 438.87 | 14.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RG24 | Native | n/a | 1920x1080 | 3 | 4.15 ms | 2 | 499.28 | 12.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.83 | 14.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGB3 | Native | n/a | 1920x1080 | 3 | 4.20 ms | 2 | 493.30 | 12.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.72 ms | 2 | 439.12 | 14.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGR3 | Native | n/a | 1920x1080 | 3 | 4.48 ms | 2 | 462.84 | 13.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 4.81 ms | 2 | 431.17 | 14.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BG24 | Native | n/a | 1920x1080 | 3 | 4.70 ms | 2 | 440.93 | 14.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 5.13 ms | 2 | 404.53 | 15.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | RGBA | Native | n/a | 1920x1080 | 3 | 4.80 ms | 2 | 431.62 | 14.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_to_rgb | green-smoothed 3x3 Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.52 ms | 2 | 375.32 | 16.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | bayer_demosaic_bilinear_3x3_to_rgb | standard 3x3 bilinear Bayer demosaic | GRBG | BGRA | Native | n/a | 1920x1080 | 3 | 5.12 ms | 2 | 404.93 | 15.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | R8 | R8 | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.03 | 14.53 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | merge_masks | row-wise OR merge of masks | GREY | GREY | Native | n/a | 1920x1080 | 3 | 4.84 ms | 2 | 428.76 | 14.51 ms | 16 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
