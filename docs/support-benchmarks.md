# Eidos Support Matrix Benchmarks

| Crate | Operation | Method | Input | Output | Path | Size | Iterations | Time/iter | Total op time | Metrics path | Scratch |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- | ---: |
| mask | threshold | fixed scalar threshold over luma source | R8 | R8 | Native | 640x480 | 100 | 1.52 ms | 151.53 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | R8 | GREY | Native | 640x480 | 100 | 1.46 ms | 145.69 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | GREY | R8 | Native | 640x480 | 100 | 1.46 ms | 146.43 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | GREY | GREY | Native | 640x480 | 100 | 1.52 ms | 151.76 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | NV12 | R8 | Native | 640x480 | 100 | 1.50 ms | 149.86 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | NV12 | GREY | Native | 640x480 | 100 | 1.51 ms | 150.77 ms | Native | 0 B |
| mask | threshold | fixed scalar threshold over luma source | YUYV | R8 | DerivedLuma | 640x480 | 100 | 1.48 ms | 147.86 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | YUYV | GREY | DerivedLuma | 640x480 | 100 | 1.46 ms | 145.57 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RG24 | R8 | DerivedLuma | 640x480 | 100 | 2.66 ms | 265.84 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RG24 | GREY | DerivedLuma | 640x480 | 100 | 2.65 ms | 265.18 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RGB3 | R8 | DerivedLuma | 640x480 | 100 | 2.62 ms | 262.14 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RGB3 | GREY | DerivedLuma | 640x480 | 100 | 2.65 ms | 264.55 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BGR3 | R8 | DerivedLuma | 640x480 | 100 | 2.57 ms | 256.54 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BGR3 | GREY | DerivedLuma | 640x480 | 100 | 2.56 ms | 256.49 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BG24 | R8 | DerivedLuma | 640x480 | 100 | 2.63 ms | 263.09 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BG24 | GREY | DerivedLuma | 640x480 | 100 | 2.60 ms | 259.87 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RGBA | R8 | DerivedLuma | 640x480 | 100 | 2.66 ms | 265.56 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | RGBA | GREY | DerivedLuma | 640x480 | 100 | 2.75 ms | 275.17 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BGRA | R8 | DerivedLuma | 640x480 | 100 | 2.57 ms | 256.98 ms | DerivedLuma | 0 B |
| mask | threshold | fixed scalar threshold over luma source | BGRA | GREY | DerivedLuma | 640x480 | 100 | 2.64 ms | 264.48 ms | DerivedLuma | 0 B |
| filter | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | 640x480 | 100 | 3.71 ms | 371.36 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | 640x480 | 100 | 3.77 ms | 377.47 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | 640x480 | 100 | 3.84 ms | 384.26 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | 640x480 | 100 | 3.80 ms | 380.34 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | 640x480 | 100 | 3.74 ms | 373.57 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | 640x480 | 100 | 3.69 ms | 369.08 ms | Native | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | 640x480 | 100 | 3.67 ms | 366.81 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | 640x480 | 100 | 3.61 ms | 361.23 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | 640x480 | 100 | 6.28 ms | 628.21 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | 640x480 | 100 | 6.52 ms | 651.97 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | 640x480 | 100 | 6.49 ms | 649.06 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | 640x480 | 100 | 6.45 ms | 644.85 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | 640x480 | 100 | 6.35 ms | 634.74 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | 640x480 | 100 | 6.24 ms | 623.64 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | 640x480 | 100 | 6.22 ms | 621.87 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | 640x480 | 100 | 6.20 ms | 620.11 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | 640x480 | 100 | 6.37 ms | 637.31 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | 640x480 | 100 | 7.94 ms | 793.59 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | 640x480 | 100 | 6.70 ms | 669.62 ms | DerivedLuma | 10.00 KiB |
| filter | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | 640x480 | 100 | 6.98 ms | 698.12 ms | DerivedLuma | 10.00 KiB |
| color | convert_to_luma | packed-color weighted luma conversion | RG24 | R8 | Converted | 640x480 | 100 | 1.04 ms | 103.88 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | RG24 | GREY | Converted | 640x480 | 100 | 1.06 ms | 105.95 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | RGB3 | R8 | Converted | 640x480 | 100 | 1.12 ms | 111.85 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | RGB3 | GREY | Converted | 640x480 | 100 | 1.06 ms | 105.56 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BGR3 | R8 | Converted | 640x480 | 100 | 918.97 us | 91.90 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BGR3 | GREY | Converted | 640x480 | 100 | 949.77 us | 94.98 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BG24 | R8 | Converted | 640x480 | 100 | 968.85 us | 96.89 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BG24 | GREY | Converted | 640x480 | 100 | 886.03 us | 88.60 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | RGBA | R8 | Converted | 640x480 | 100 | 1.16 ms | 115.87 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | RGBA | GREY | Converted | 640x480 | 100 | 1.04 ms | 104.46 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BGRA | R8 | Converted | 640x480 | 100 | 860.16 us | 86.02 ms | Converted | 0 B |
| color | convert_to_luma | packed-color weighted luma conversion | BGRA | GREY | Converted | 640x480 | 100 | 868.58 us | 86.86 ms | Converted | 0 B |
| motion | difference | absolute luma difference with threshold | R8 | R8 | Native | 640x480 | 100 | 3.58 ms | 357.81 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | R8 | GREY | Native | 640x480 | 100 | 3.52 ms | 351.64 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | GREY | R8 | Native | 640x480 | 100 | 3.62 ms | 362.00 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | GREY | GREY | Native | 640x480 | 100 | 3.51 ms | 351.05 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | NV12 | R8 | Native | 640x480 | 100 | 3.63 ms | 362.94 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | NV12 | GREY | Native | 640x480 | 100 | 3.52 ms | 351.85 ms | Native | 0 B |
| motion | difference | absolute luma difference with threshold | YUYV | R8 | DerivedLuma | 640x480 | 100 | 3.58 ms | 357.52 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | YUYV | GREY | DerivedLuma | 640x480 | 100 | 3.40 ms | 339.89 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RG24 | R8 | DerivedLuma | 640x480 | 100 | 6.29 ms | 629.18 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RG24 | GREY | DerivedLuma | 640x480 | 100 | 6.34 ms | 634.27 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RGB3 | R8 | DerivedLuma | 640x480 | 100 | 5.76 ms | 575.70 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RGB3 | GREY | DerivedLuma | 640x480 | 100 | 5.65 ms | 565.07 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BGR3 | R8 | DerivedLuma | 640x480 | 100 | 5.53 ms | 553.12 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BGR3 | GREY | DerivedLuma | 640x480 | 100 | 5.65 ms | 564.76 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BG24 | R8 | DerivedLuma | 640x480 | 100 | 5.50 ms | 549.60 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BG24 | GREY | DerivedLuma | 640x480 | 100 | 5.47 ms | 547.43 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RGBA | R8 | DerivedLuma | 640x480 | 100 | 5.57 ms | 556.98 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | RGBA | GREY | DerivedLuma | 640x480 | 100 | 5.58 ms | 558.32 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BGRA | R8 | DerivedLuma | 640x480 | 100 | 5.68 ms | 568.26 ms | DerivedLuma | 0 B |
| motion | difference | absolute luma difference with threshold | BGRA | GREY | DerivedLuma | 640x480 | 100 | 5.59 ms | 559.50 ms | DerivedLuma | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | R8 | R8 | Native | 640x480 | 100 | 1.01 ms | 101.30 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | GREY | GREY | Native | 640x480 | 100 | 1.05 ms | 105.03 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | RG24 | RG24 | Native | 640x480 | 100 | 1.08 ms | 108.13 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | RGB3 | RGB3 | Native | 640x480 | 100 | 985.87 us | 98.59 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | BGR3 | BGR3 | Native | 640x480 | 100 | 990.26 us | 99.03 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | BG24 | BG24 | Native | 640x480 | 100 | 965.60 us | 96.56 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | RGBA | RGBA | Native | 640x480 | 100 | 963.79 us | 96.38 ms | Native | 0 B |
| geometry | resize_nearest | nearest-neighbor resampling | BGRA | BGRA | Native | 640x480 | 100 | 962.37 us | 96.24 ms | Native | 0 B |
| contour | connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | 640x480 | 100 | 10.85 ms | 1085.10 ms | Native | 2.00 MiB |
| contour | connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | 640x480 | 100 | 10.65 ms | 1065.23 ms | Native | 2.00 MiB |
