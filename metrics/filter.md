# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 640x480 | 1 | 3.66 ms | 11 | 83.91 | 3.66 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 640x480 | 1 | 3.64 ms | 11 | 84.29 | 3.64 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 640x480 | 1 | 3.64 ms | 11 | 84.49 | 3.64 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 640x480 | 1 | 4.78 ms | 15 | 64.29 | 4.78 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 640x480 | 1 | 3.62 ms | 11 | 84.98 | 3.62 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 640x480 | 1 | 4.15 ms | 13 | 74.06 | 4.15 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 4.34 ms | 14 | 70.76 | 4.34 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 3.74 ms | 12 | 82.12 | 3.74 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.84 ms | 19 | 52.57 | 5.84 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 6.00 ms | 19 | 51.18 | 6.00 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.95 ms | 19 | 51.65 | 5.95 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.83 ms | 18 | 52.69 | 5.83 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.73 ms | 18 | 53.57 | 5.73 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.97 ms | 19 | 51.46 | 5.97 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.70 ms | 18 | 53.88 | 5.70 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.69 ms | 18 | 53.99 | 5.69 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 6.12 ms | 19 | 50.21 | 6.12 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.85 ms | 19 | 52.54 | 5.85 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.68 ms | 18 | 54.13 | 5.68 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 640x480 | 1 | 5.74 ms | 18 | 53.48 | 5.74 ms | 10.00 KiB | 0.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | R8 | R8 | Native | n/a | 640x480 | 1 | 61.11 ms | 198 | 5.03 | 61.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | GREY | R8 | Native | n/a | 640x480 | 1 | 58.51 ms | 190 | 5.25 | 58.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | NV12 | R8 | Native | n/a | 640x480 | 1 | 61.59 ms | 200 | 4.99 | 61.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 62.52 ms | 203 | 4.91 | 62.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 67.92 ms | 221 | 4.52 | 67.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.62 ms | 229 | 4.35 | 70.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 77.75 ms | 253 | 3.95 | 77.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.39 ms | 238 | 4.19 | 73.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.85 ms | 240 | 4.16 | 73.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.82 ms | 230 | 4.34 | 70.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | R8 | R8 | Native | n/a | 640x480 | 1 | 70.30 ms | 228 | 4.37 | 70.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | GREY | R8 | Native | n/a | 640x480 | 1 | 63.97 ms | 208 | 4.80 | 63.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | NV12 | R8 | Native | n/a | 640x480 | 1 | 61.31 ms | 199 | 5.01 | 61.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 59.49 ms | 193 | 5.16 | 59.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 68.00 ms | 221 | 4.52 | 68.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 68.34 ms | 222 | 4.50 | 68.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 66.85 ms | 217 | 4.60 | 66.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 65.67 ms | 213 | 4.68 | 65.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 67.44 ms | 219 | 4.56 | 67.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 67.98 ms | 221 | 4.52 | 67.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | R8 | R8 | Native | n/a | 640x480 | 1 | 57.30 ms | 186 | 5.36 | 57.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | GREY | R8 | Native | n/a | 640x480 | 1 | 56.96 ms | 185 | 5.39 | 56.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | NV12 | R8 | Native | n/a | 640x480 | 1 | 57.09 ms | 185 | 5.38 | 57.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 56.76 ms | 184 | 5.41 | 56.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 64.28 ms | 209 | 4.78 | 64.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 64.35 ms | 209 | 4.77 | 64.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 64.96 ms | 211 | 4.73 | 64.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 65.15 ms | 212 | 4.72 | 65.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 68.68 ms | 223 | 4.47 | 68.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 67.40 ms | 219 | 4.56 | 67.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | R8 | R8 | Native | n/a | 640x480 | 1 | 33.01 ms | 107 | 9.31 | 33.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | GREY | R8 | Native | n/a | 640x480 | 1 | 32.65 ms | 106 | 9.41 | 32.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | NV12 | R8 | Native | n/a | 640x480 | 1 | 32.46 ms | 105 | 9.46 | 32.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 32.63 ms | 106 | 9.41 | 32.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 39.58 ms | 128 | 7.76 | 39.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 42.22 ms | 137 | 7.28 | 42.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 37.21 ms | 121 | 8.25 | 37.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 39.16 ms | 127 | 7.84 | 39.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 38.85 ms | 126 | 7.91 | 38.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 42.26 ms | 137 | 7.27 | 42.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | R8 | R8 | Native | n/a | 640x480 | 1 | 56.53 ms | 184 | 5.43 | 56.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | GREY | R8 | Native | n/a | 640x480 | 1 | 54.92 ms | 178 | 5.59 | 54.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | NV12 | R8 | Native | n/a | 640x480 | 1 | 58.20 ms | 189 | 5.28 | 58.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 57.52 ms | 187 | 5.34 | 57.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 71.19 ms | 231 | 4.32 | 71.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.71 ms | 230 | 4.34 | 70.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.88 ms | 240 | 4.16 | 73.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 69.65 ms | 226 | 4.41 | 69.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 79.38 ms | 258 | 3.87 | 79.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 79.99 ms | 260 | 3.84 | 79.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | R8 | R8 | Native | n/a | 640x480 | 1 | 67.62 ms | 220 | 4.54 | 67.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | GREY | R8 | Native | n/a | 640x480 | 1 | 65.04 ms | 211 | 4.72 | 65.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 640x480 | 1 | 63.85 ms | 207 | 4.81 | 63.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 65.62 ms | 213 | 4.68 | 65.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 76.36 ms | 248 | 4.02 | 76.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 80.56 ms | 262 | 3.81 | 80.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 75.80 ms | 246 | 4.05 | 75.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 80.45 ms | 261 | 3.82 | 80.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 77.67 ms | 252 | 3.96 | 77.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.30 ms | 238 | 4.19 | 73.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | R8 | R8 | Native | n/a | 640x480 | 1 | 61.73 ms | 200 | 4.98 | 61.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | GREY | R8 | Native | n/a | 640x480 | 1 | 61.52 ms | 200 | 4.99 | 61.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | NV12 | R8 | Native | n/a | 640x480 | 1 | 63.02 ms | 205 | 4.87 | 63.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.26 ms | 199 | 5.01 | 61.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 76.22 ms | 248 | 4.03 | 76.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 79.17 ms | 257 | 3.88 | 79.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.67 ms | 239 | 4.17 | 73.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 74.68 ms | 243 | 4.11 | 74.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 74.14 ms | 241 | 4.14 | 74.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 69.47 ms | 226 | 4.42 | 69.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | R8 | R8 | Native | n/a | 640x480 | 1 | 420.02 us | 1 | 731.40 | 420.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | GREY | R8 | Native | n/a | 640x480 | 1 | 421.60 us | 1 | 728.66 | 421.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | NV12 | R8 | Native | n/a | 640x480 | 1 | 423.39 us | 1 | 725.58 | 423.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | R8 | R8 | Native | n/a | 640x480 | 1 | 427.67 us | 1 | 718.32 | 427.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | GREY | R8 | Native | n/a | 640x480 | 1 | 424.62 us | 1 | 723.48 | 424.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | NV12 | R8 | Native | n/a | 640x480 | 1 | 425.01 us | 1 | 722.81 | 425.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 640x480 | 1 | 97.75 us | 0 | 3142.65 | 97.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 640x480 | 1 | 95.15 us | 0 | 3228.55 | 95.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 640x480 | 1 | 95.13 us | 0 | 3229.20 | 95.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | R8 | R8 | Native | n/a | 640x480 | 1 | 92.88 ms | 302 | 3.31 | 92.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | GREY | R8 | Native | n/a | 640x480 | 1 | 93.99 ms | 305 | 3.27 | 93.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | NV12 | R8 | Native | n/a | 640x480 | 1 | 95.18 ms | 309 | 3.23 | 95.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 93.87 ms | 305 | 3.27 | 93.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 112.84 ms | 367 | 2.72 | 112.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 114.12 ms | 371 | 2.69 | 114.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 113.89 ms | 370 | 2.70 | 113.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 114.41 ms | 372 | 2.69 | 114.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 116.29 ms | 378 | 2.64 | 116.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 115.14 ms | 374 | 2.67 | 115.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | R8 | R8 | Native | n/a | 640x480 | 1 | 55.88 ms | 181 | 5.50 | 55.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | GREY | R8 | Native | n/a | 640x480 | 1 | 55.72 ms | 181 | 5.51 | 55.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | NV12 | R8 | Native | n/a | 640x480 | 1 | 63.82 ms | 207 | 4.81 | 63.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 57.86 ms | 188 | 5.31 | 57.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 68.82 ms | 224 | 4.46 | 68.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 75.45 ms | 245 | 4.07 | 75.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 67.43 ms | 219 | 4.56 | 67.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 66.27 ms | 215 | 4.64 | 66.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 82.12 ms | 267 | 3.74 | 82.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 66.40 ms | 216 | 4.63 | 66.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | R8 | R8 | Native | n/a | 640x480 | 1 | 61.52 ms | 200 | 4.99 | 61.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | GREY | R8 | Native | n/a | 640x480 | 1 | 62.40 ms | 203 | 4.92 | 62.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | NV12 | R8 | Native | n/a | 640x480 | 1 | 63.02 ms | 205 | 4.87 | 63.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 65.36 ms | 212 | 4.70 | 65.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 73.95 ms | 240 | 4.15 | 73.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 74.13 ms | 241 | 4.14 | 74.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.76 ms | 230 | 4.34 | 70.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 74.93 ms | 243 | 4.10 | 74.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 72.66 ms | 236 | 4.23 | 72.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 69.59 ms | 226 | 4.41 | 69.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | R8 | R8 | Native | n/a | 640x480 | 1 | 213.42 ms | 694 | 1.44 | 213.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | GREY | R8 | Native | n/a | 640x480 | 1 | 213.12 ms | 693 | 1.44 | 213.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | NV12 | R8 | Native | n/a | 640x480 | 1 | 209.53 ms | 682 | 1.47 | 209.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 218.44 ms | 711 | 1.41 | 218.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 250.21 ms | 814 | 1.23 | 250.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 247.33 ms | 805 | 1.24 | 247.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 242.69 ms | 790 | 1.27 | 242.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 253.64 ms | 825 | 1.21 | 253.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 253.98 ms | 826 | 1.21 | 253.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 248.78 ms | 809 | 1.23 | 248.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | R8 | R8 | Native | n/a | 640x480 | 1 | 56.43 ms | 183 | 5.44 | 56.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | GREY | R8 | Native | n/a | 640x480 | 1 | 58.72 ms | 191 | 5.23 | 58.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | NV12 | R8 | Native | n/a | 640x480 | 1 | 57.53 ms | 187 | 5.34 | 57.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 56.51 ms | 183 | 5.44 | 56.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 66.53 ms | 216 | 4.62 | 66.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 66.06 ms | 215 | 4.65 | 66.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.21 ms | 228 | 4.38 | 70.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 75.76 ms | 246 | 4.05 | 75.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 70.35 ms | 229 | 4.37 | 70.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 68.17 ms | 221 | 4.51 | 68.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | R8 | R8 | Native | n/a | 640x480 | 1 | 1.42 ms | 4 | 216.61 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | GREY | R8 | Native | n/a | 640x480 | 1 | 1.75 ms | 5 | 175.13 | 1.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | NV12 | R8 | Native | n/a | 640x480 | 1 | 1.38 ms | 4 | 222.89 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | R8 | R8 | Native | n/a | 640x480 | 1 | 10.29 ms | 33 | 29.85 | 10.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | GREY | R8 | Native | n/a | 640x480 | 1 | 9.69 ms | 31 | 31.72 | 9.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | NV12 | R8 | Native | n/a | 640x480 | 1 | 9.62 ms | 31 | 31.92 | 9.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 9.70 ms | 31 | 31.68 | 9.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 10.79 ms | 35 | 28.46 | 10.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 10.87 ms | 35 | 28.25 | 10.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 10.59 ms | 34 | 29.01 | 10.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 11.80 ms | 38 | 26.04 | 11.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 11.31 ms | 36 | 27.17 | 11.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 10.63 ms | 34 | 28.90 | 10.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | R8 | R8 | Native | n/a | 640x480 | 1 | 99.49 us | 0 | 3087.69 | 99.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | GREY | R8 | Native | n/a | 640x480 | 1 | 98.92 us | 0 | 3105.48 | 98.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | NV12 | R8 | Native | n/a | 640x480 | 1 | 146.20 us | 0 | 2101.20 | 146.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | R8 | R8 | Native | n/a | 640x480 | 1 | 207.91 us | 0 | 1477.54 | 207.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | GREY | R8 | Native | n/a | 640x480 | 1 | 202.15 us | 0 | 1519.64 | 202.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | NV12 | R8 | Native | n/a | 640x480 | 1 | 346.06 us | 1 | 887.72 | 346.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | R8 | R8 | Native | n/a | 640x480 | 1 | 67.70 ms | 220 | 4.54 | 67.70 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | GREY | R8 | Native | n/a | 640x480 | 1 | 65.62 ms | 213 | 4.68 | 65.62 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | NV12 | R8 | Native | n/a | 640x480 | 1 | 61.68 ms | 200 | 4.98 | 61.68 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.52 ms | 200 | 4.99 | 61.52 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 60.92 ms | 198 | 5.04 | 60.92 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 60.59 ms | 197 | 5.07 | 60.59 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 60.25 ms | 196 | 5.10 | 60.25 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 63.06 ms | 205 | 4.87 | 63.06 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 62.76 ms | 204 | 4.89 | 62.76 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 64.15 ms | 208 | 4.79 | 64.15 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 640x480 | 1 | 63.67 ms | 207 | 4.83 | 63.67 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 640x480 | 1 | 63.34 ms | 206 | 4.85 | 63.34 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 640x480 | 1 | 61.62 ms | 200 | 4.99 | 61.62 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.11 ms | 198 | 5.03 | 61.11 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 63.27 ms | 205 | 4.86 | 63.27 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.15 ms | 199 | 5.02 | 61.15 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.37 ms | 199 | 5.01 | 61.37 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 640x480 | 1 | 61.35 ms | 199 | 5.01 | 61.35 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 640x480 | 1 | 59.13 ms | 192 | 5.20 | 59.13 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 640x480 | 1 | 57.86 ms | 188 | 5.31 | 57.86 ms | 300.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | R8 | R8 | Native | n/a | 640x480 | 1 | 7.61 ms | 24 | 40.36 | 7.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | GREY | R8 | Native | n/a | 640x480 | 1 | 7.33 ms | 23 | 41.89 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | NV12 | R8 | Native | n/a | 640x480 | 1 | 7.30 ms | 23 | 42.06 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1280x720 | 1 | 11.89 ms | 12 | 77.53 | 11.89 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1280x720 | 1 | 13.99 ms | 15 | 65.88 | 13.99 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1280x720 | 1 | 12.89 ms | 13 | 71.49 | 12.89 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1280x720 | 1 | 13.22 ms | 14 | 69.69 | 13.22 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1280x720 | 1 | 12.59 ms | 13 | 73.19 | 12.59 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1280x720 | 1 | 11.24 ms | 12 | 81.96 | 11.24 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 11.94 ms | 12 | 77.20 | 11.94 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 13.75 ms | 14 | 67.00 | 13.75 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 25.52 ms | 27 | 36.11 | 25.52 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 28.02 ms | 30 | 32.90 | 28.02 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 18.68 ms | 20 | 49.34 | 18.68 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 21.29 ms | 23 | 43.29 | 21.29 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 19.80 ms | 21 | 46.55 | 19.80 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 17.64 ms | 19 | 52.24 | 17.64 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 18.77 ms | 20 | 49.11 | 18.77 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 19.92 ms | 21 | 46.26 | 19.92 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 19.85 ms | 21 | 46.42 | 19.85 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 18.49 ms | 20 | 49.84 | 18.49 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1280x720 | 1 | 19.45 ms | 21 | 47.38 | 19.45 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1280x720 | 1 | 18.59 ms | 20 | 49.57 | 18.59 ms | 20.00 KiB | 0.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | R8 | R8 | Native | n/a | 1280x720 | 1 | 175.21 ms | 190 | 5.26 | 175.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | GREY | R8 | Native | n/a | 1280x720 | 1 | 175.03 ms | 189 | 5.27 | 175.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | NV12 | R8 | Native | n/a | 1280x720 | 1 | 170.05 ms | 184 | 5.42 | 170.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 170.39 ms | 184 | 5.41 | 170.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 195.79 ms | 212 | 4.71 | 195.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 191.50 ms | 207 | 4.81 | 191.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 194.61 ms | 211 | 4.74 | 194.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 191.56 ms | 207 | 4.81 | 191.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 204.47 ms | 221 | 4.51 | 204.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.46 ms | 209 | 4.76 | 193.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | R8 | R8 | Native | n/a | 1280x720 | 1 | 177.64 ms | 192 | 5.19 | 177.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | GREY | R8 | Native | n/a | 1280x720 | 1 | 175.29 ms | 190 | 5.26 | 175.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | NV12 | R8 | Native | n/a | 1280x720 | 1 | 179.41 ms | 194 | 5.14 | 179.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 176.15 ms | 191 | 5.23 | 176.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 204.28 ms | 221 | 4.51 | 204.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 198.61 ms | 215 | 4.64 | 198.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 200.78 ms | 217 | 4.59 | 200.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 206.39 ms | 223 | 4.47 | 206.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 221.06 ms | 239 | 4.17 | 221.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 215.67 ms | 234 | 4.27 | 215.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | R8 | R8 | Native | n/a | 1280x720 | 1 | 173.45 ms | 188 | 5.31 | 173.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | GREY | R8 | Native | n/a | 1280x720 | 1 | 187.80 ms | 203 | 4.91 | 187.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | NV12 | R8 | Native | n/a | 1280x720 | 1 | 168.82 ms | 183 | 5.46 | 168.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 175.02 ms | 189 | 5.27 | 175.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 198.81 ms | 215 | 4.64 | 198.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 196.14 ms | 212 | 4.70 | 196.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.37 ms | 209 | 4.77 | 193.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 191.09 ms | 207 | 4.82 | 191.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 192.92 ms | 209 | 4.78 | 192.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.61 ms | 210 | 4.76 | 193.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | R8 | R8 | Native | n/a | 1280x720 | 1 | 95.04 ms | 103 | 9.70 | 95.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | GREY | R8 | Native | n/a | 1280x720 | 1 | 98.16 ms | 106 | 9.39 | 98.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | NV12 | R8 | Native | n/a | 1280x720 | 1 | 98.09 ms | 106 | 9.40 | 98.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 96.04 ms | 104 | 9.60 | 96.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 108.07 ms | 117 | 8.53 | 108.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 108.16 ms | 117 | 8.52 | 108.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 107.58 ms | 116 | 8.57 | 107.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 107.80 ms | 116 | 8.55 | 107.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 108.07 ms | 117 | 8.53 | 108.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 107.39 ms | 116 | 8.58 | 107.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | R8 | R8 | Native | n/a | 1280x720 | 1 | 163.81 ms | 177 | 5.63 | 163.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | GREY | R8 | Native | n/a | 1280x720 | 1 | 165.15 ms | 179 | 5.58 | 165.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | NV12 | R8 | Native | n/a | 1280x720 | 1 | 170.05 ms | 184 | 5.42 | 170.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 180.40 ms | 195 | 5.11 | 180.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 200.10 ms | 217 | 4.61 | 200.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 202.66 ms | 219 | 4.55 | 202.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 194.67 ms | 211 | 4.73 | 194.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 196.30 ms | 213 | 4.69 | 196.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 194.41 ms | 210 | 4.74 | 194.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.63 ms | 210 | 4.76 | 193.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1280x720 | 1 | 182.13 ms | 197 | 5.06 | 182.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1280x720 | 1 | 181.12 ms | 196 | 5.09 | 181.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1280x720 | 1 | 179.57 ms | 194 | 5.13 | 179.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 183.56 ms | 199 | 5.02 | 183.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 215.31 ms | 233 | 4.28 | 215.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 217.98 ms | 236 | 4.23 | 217.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 212.59 ms | 230 | 4.34 | 212.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 216.81 ms | 235 | 4.25 | 216.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 222.02 ms | 240 | 4.15 | 222.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 215.40 ms | 233 | 4.28 | 215.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | R8 | R8 | Native | n/a | 1280x720 | 1 | 164.84 ms | 178 | 5.59 | 164.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | GREY | R8 | Native | n/a | 1280x720 | 1 | 169.91 ms | 184 | 5.42 | 169.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | NV12 | R8 | Native | n/a | 1280x720 | 1 | 168.35 ms | 182 | 5.47 | 168.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 166.31 ms | 180 | 5.54 | 166.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 197.88 ms | 214 | 4.66 | 197.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 200.76 ms | 217 | 4.59 | 200.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 198.42 ms | 215 | 4.64 | 198.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 198.54 ms | 215 | 4.64 | 198.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 198.20 ms | 215 | 4.65 | 198.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 199.72 ms | 216 | 4.61 | 199.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.26 ms | 1 | 731.05 | 1.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | GREY | R8 | Native | n/a | 1280x720 | 1 | 1.35 ms | 1 | 680.70 | 1.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | NV12 | R8 | Native | n/a | 1280x720 | 1 | 1.27 ms | 1 | 727.24 | 1.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | R8 | R8 | Native | n/a | 1280x720 | 1 | 1.29 ms | 1 | 711.82 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | GREY | R8 | Native | n/a | 1280x720 | 1 | 1.29 ms | 1 | 711.85 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | NV12 | R8 | Native | n/a | 1280x720 | 1 | 1.27 ms | 1 | 723.91 | 1.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1280x720 | 1 | 281.44 us | 0 | 3274.54 | 281.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1280x720 | 1 | 279.96 us | 0 | 3291.85 | 279.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1280x720 | 1 | 348.64 us | 0 | 2643.38 | 348.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | R8 | R8 | Native | n/a | 1280x720 | 1 | 282.24 ms | 306 | 3.27 | 282.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | GREY | R8 | Native | n/a | 1280x720 | 1 | 282.61 ms | 306 | 3.26 | 282.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | NV12 | R8 | Native | n/a | 1280x720 | 1 | 285.81 ms | 310 | 3.22 | 285.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 280.10 ms | 303 | 3.29 | 280.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 337.70 ms | 366 | 2.73 | 337.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 330.82 ms | 358 | 2.79 | 330.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 332.86 ms | 361 | 2.77 | 332.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 332.55 ms | 360 | 2.77 | 332.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 331.83 ms | 360 | 2.78 | 331.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 334.32 ms | 362 | 2.76 | 334.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | R8 | R8 | Native | n/a | 1280x720 | 1 | 163.52 ms | 177 | 5.64 | 163.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | GREY | R8 | Native | n/a | 1280x720 | 1 | 167.35 ms | 181 | 5.51 | 167.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | NV12 | R8 | Native | n/a | 1280x720 | 1 | 167.04 ms | 181 | 5.52 | 167.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 164.94 ms | 178 | 5.59 | 164.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 184.35 ms | 200 | 5.00 | 184.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 189.49 ms | 205 | 4.86 | 189.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 183.54 ms | 199 | 5.02 | 183.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 182.67 ms | 198 | 5.05 | 182.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 183.30 ms | 198 | 5.03 | 183.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 184.41 ms | 200 | 5.00 | 184.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | R8 | R8 | Native | n/a | 1280x720 | 1 | 181.04 ms | 196 | 5.09 | 181.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | GREY | R8 | Native | n/a | 1280x720 | 1 | 177.56 ms | 192 | 5.19 | 177.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | NV12 | R8 | Native | n/a | 1280x720 | 1 | 179.59 ms | 194 | 5.13 | 179.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 179.31 ms | 194 | 5.14 | 179.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 207.49 ms | 225 | 4.44 | 207.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 206.40 ms | 223 | 4.47 | 206.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 202.27 ms | 219 | 4.56 | 202.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 205.99 ms | 223 | 4.47 | 205.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 208.85 ms | 226 | 4.41 | 208.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 208.43 ms | 226 | 4.42 | 208.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | R8 | R8 | Native | n/a | 1280x720 | 1 | 612.02 ms | 664 | 1.51 | 612.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | GREY | R8 | Native | n/a | 1280x720 | 1 | 621.75 ms | 674 | 1.48 | 621.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | NV12 | R8 | Native | n/a | 1280x720 | 1 | 620.72 ms | 673 | 1.48 | 620.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 610.44 ms | 662 | 1.51 | 610.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 719.88 ms | 781 | 1.28 | 719.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 730.13 ms | 792 | 1.26 | 730.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 717.41 ms | 778 | 1.28 | 717.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 725.53 ms | 787 | 1.27 | 725.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 728.05 ms | 789 | 1.27 | 728.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 732.27 ms | 794 | 1.26 | 732.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | R8 | R8 | Native | n/a | 1280x720 | 1 | 164.20 ms | 178 | 5.61 | 164.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | GREY | R8 | Native | n/a | 1280x720 | 1 | 164.93 ms | 178 | 5.59 | 164.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | NV12 | R8 | Native | n/a | 1280x720 | 1 | 165.50 ms | 179 | 5.57 | 165.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 165.10 ms | 179 | 5.58 | 165.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 196.02 ms | 212 | 4.70 | 196.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 192.99 ms | 209 | 4.78 | 192.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.96 ms | 210 | 4.75 | 193.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 196.51 ms | 213 | 4.69 | 196.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 195.21 ms | 211 | 4.72 | 195.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 193.08 ms | 209 | 4.77 | 193.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | R8 | R8 | Native | n/a | 1280x720 | 1 | 3.96 ms | 4 | 232.63 | 3.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | GREY | R8 | Native | n/a | 1280x720 | 1 | 3.95 ms | 4 | 233.18 | 3.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | NV12 | R8 | Native | n/a | 1280x720 | 1 | 3.91 ms | 4 | 235.73 | 3.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | R8 | R8 | Native | n/a | 1280x720 | 1 | 27.95 ms | 30 | 32.97 | 27.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | GREY | R8 | Native | n/a | 1280x720 | 1 | 28.03 ms | 30 | 32.88 | 28.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | NV12 | R8 | Native | n/a | 1280x720 | 1 | 28.57 ms | 31 | 32.25 | 28.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 28.22 ms | 30 | 32.66 | 28.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 31.26 ms | 33 | 29.48 | 31.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 30.85 ms | 33 | 29.88 | 30.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 31.77 ms | 34 | 29.01 | 31.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 30.83 ms | 33 | 29.90 | 30.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 31.94 ms | 34 | 28.85 | 31.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 31.24 ms | 33 | 29.50 | 31.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | R8 | R8 | Native | n/a | 1280x720 | 1 | 291.35 us | 0 | 3163.16 | 291.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | GREY | R8 | Native | n/a | 1280x720 | 1 | 282.31 us | 0 | 3264.55 | 282.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | NV12 | R8 | Native | n/a | 1280x720 | 1 | 284.67 us | 0 | 3237.39 | 284.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | R8 | R8 | Native | n/a | 1280x720 | 1 | 572.72 us | 0 | 1609.17 | 572.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | GREY | R8 | Native | n/a | 1280x720 | 1 | 577.93 us | 0 | 1594.66 | 577.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | NV12 | R8 | Native | n/a | 1280x720 | 1 | 655.80 us | 0 | 1405.31 | 655.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | R8 | R8 | Native | n/a | 1280x720 | 1 | 174.18 ms | 189 | 5.29 | 174.18 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | GREY | R8 | Native | n/a | 1280x720 | 1 | 172.79 ms | 187 | 5.33 | 172.79 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1280x720 | 1 | 174.38 ms | 189 | 5.28 | 174.38 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 172.20 ms | 186 | 5.35 | 172.20 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 171.81 ms | 186 | 5.36 | 171.81 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 170.98 ms | 185 | 5.39 | 170.98 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 172.98 ms | 187 | 5.33 | 172.98 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 178.40 ms | 193 | 5.17 | 178.40 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 177.10 ms | 192 | 5.20 | 177.10 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 174.64 ms | 189 | 5.28 | 174.64 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1280x720 | 1 | 171.60 ms | 186 | 5.37 | 171.60 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1280x720 | 1 | 175.36 ms | 190 | 5.26 | 175.36 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1280x720 | 1 | 173.81 ms | 188 | 5.30 | 173.81 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1280x720 | 1 | 195.04 ms | 211 | 4.73 | 195.04 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 260.43 ms | 282 | 3.54 | 260.43 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 219.15 ms | 237 | 4.21 | 219.15 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 232.41 ms | 252 | 3.97 | 232.41 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1280x720 | 1 | 172.78 ms | 187 | 5.33 | 172.78 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 175.65 ms | 190 | 5.25 | 175.65 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1280x720 | 1 | 173.17 ms | 187 | 5.32 | 173.17 ms | 900.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | R8 | R8 | Native | n/a | 1280x720 | 1 | 24.82 ms | 26 | 37.13 | 24.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | GREY | R8 | Native | n/a | 1280x720 | 1 | 24.87 ms | 26 | 37.05 | 24.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | NV12 | R8 | Native | n/a | 1280x720 | 1 | 24.96 ms | 27 | 36.93 | 24.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 1920x1080 | 1 | 25.11 ms | 12 | 82.58 | 25.11 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 1920x1080 | 1 | 27.11 ms | 13 | 76.48 | 27.11 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 1920x1080 | 1 | 27.03 ms | 13 | 76.73 | 27.03 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 1920x1080 | 1 | 27.42 ms | 13 | 75.61 | 27.42 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 1920x1080 | 1 | 24.27 ms | 11 | 85.45 | 24.27 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 1920x1080 | 1 | 24.53 ms | 11 | 84.53 | 24.53 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 24.22 ms | 11 | 85.60 | 24.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 24.51 ms | 11 | 84.61 | 24.51 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.77 ms | 19 | 52.14 | 39.77 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 40.22 ms | 19 | 51.56 | 40.22 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.10 ms | 18 | 53.03 | 39.10 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 40.94 ms | 19 | 50.64 | 40.94 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 38.43 ms | 18 | 53.96 | 38.43 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 45.30 ms | 21 | 45.77 | 45.30 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.06 ms | 18 | 53.09 | 39.06 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.49 ms | 19 | 52.52 | 39.49 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.88 ms | 19 | 52.00 | 39.88 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.90 ms | 19 | 51.97 | 39.90 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.72 ms | 19 | 52.21 | 39.72 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 1920x1080 | 1 | 39.74 ms | 19 | 52.18 | 39.74 ms | 30.00 KiB | 0.01 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | R8 | R8 | Native | n/a | 1920x1080 | 1 | 367.03 ms | 177 | 5.65 | 367.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | GREY | R8 | Native | n/a | 1920x1080 | 1 | 366.67 ms | 176 | 5.66 | 366.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 367.23 ms | 177 | 5.65 | 367.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 366.32 ms | 176 | 5.66 | 366.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 446.08 ms | 215 | 4.65 | 446.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 440.47 ms | 212 | 4.71 | 440.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 447.92 ms | 216 | 4.63 | 447.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 474.16 ms | 228 | 4.37 | 474.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 427.26 ms | 206 | 4.85 | 427.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | integer-kernel Gaussian blur | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 426.79 ms | 205 | 4.86 | 426.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | R8 | R8 | Native | n/a | 1920x1080 | 1 | 389.87 ms | 188 | 5.32 | 389.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | GREY | R8 | Native | n/a | 1920x1080 | 1 | 387.67 ms | 186 | 5.35 | 387.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 389.68 ms | 187 | 5.32 | 389.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 385.57 ms | 185 | 5.38 | 385.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 430.64 ms | 207 | 4.82 | 430.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 434.97 ms | 209 | 4.77 | 434.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 429.14 ms | 206 | 4.83 | 429.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 438.99 ms | 211 | 4.72 | 438.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 440.69 ms | 212 | 4.71 | 440.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | windowed median blur | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 442.72 ms | 213 | 4.68 | 442.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | R8 | R8 | Native | n/a | 1920x1080 | 1 | 379.16 ms | 182 | 5.47 | 379.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | GREY | R8 | Native | n/a | 1920x1080 | 1 | 375.75 ms | 181 | 5.52 | 375.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 373.71 ms | 180 | 5.55 | 373.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 378.87 ms | 182 | 5.47 | 378.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 432.80 ms | 208 | 4.79 | 432.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 448.97 ms | 216 | 4.62 | 448.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 435.36 ms | 209 | 4.76 | 435.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 442.09 ms | 213 | 4.69 | 442.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 431.26 ms | 207 | 4.81 | 431.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | i16 luma convolution | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 439.55 ms | 211 | 4.72 | 439.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | R8 | R8 | Native | n/a | 1920x1080 | 1 | 215.48 ms | 103 | 9.62 | 215.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | GREY | R8 | Native | n/a | 1920x1080 | 1 | 210.47 ms | 101 | 9.85 | 210.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 216.78 ms | 104 | 9.57 | 216.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 211.72 ms | 102 | 9.79 | 211.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 242.26 ms | 116 | 8.56 | 242.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 242.68 ms | 117 | 8.54 | 242.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 250.42 ms | 120 | 8.28 | 250.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 239.60 ms | 115 | 8.65 | 239.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 243.36 ms | 117 | 8.52 | 243.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | single-kernel edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 236.85 ms | 114 | 8.75 | 236.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | R8 | R8 | Native | n/a | 1920x1080 | 1 | 374.28 ms | 180 | 5.54 | 374.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | GREY | R8 | Native | n/a | 1920x1080 | 1 | 379.41 ms | 182 | 5.47 | 379.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 416.24 ms | 200 | 4.98 | 416.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 423.99 ms | 204 | 4.89 | 423.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 445.06 ms | 214 | 4.66 | 445.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 430.51 ms | 207 | 4.82 | 430.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 429.32 ms | 207 | 4.83 | 429.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 435.14 ms | 209 | 4.77 | 435.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 434.88 ms | 209 | 4.77 | 434.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 431.03 ms | 207 | 4.81 | 431.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | R8 | R8 | Native | n/a | 1920x1080 | 1 | 402.45 ms | 194 | 5.15 | 402.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | GREY | R8 | Native | n/a | 1920x1080 | 1 | 406.87 ms | 196 | 5.10 | 406.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 404.18 ms | 194 | 5.13 | 404.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 399.02 ms | 192 | 5.20 | 399.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 472.06 ms | 227 | 4.39 | 472.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 469.36 ms | 226 | 4.42 | 469.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 476.80 ms | 229 | 4.35 | 476.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 481.39 ms | 232 | 4.31 | 481.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 476.94 ms | 230 | 4.35 | 476.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 479.35 ms | 231 | 4.33 | 479.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | R8 | R8 | Native | n/a | 1920x1080 | 1 | 377.21 ms | 181 | 5.50 | 377.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | GREY | R8 | Native | n/a | 1920x1080 | 1 | 371.59 ms | 179 | 5.58 | 371.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 372.24 ms | 179 | 5.57 | 372.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 366.90 ms | 176 | 5.65 | 366.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 445.01 ms | 214 | 4.66 | 445.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 442.86 ms | 213 | 4.68 | 442.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 453.21 ms | 218 | 4.58 | 453.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 454.46 ms | 219 | 4.56 | 454.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 452.41 ms | 218 | 4.58 | 452.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | f32 luma convolution | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 444.86 ms | 214 | 4.66 | 444.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.83 ms | 1 | 732.50 | 2.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | GREY | R8 | Native | n/a | 1920x1080 | 1 | 2.75 ms | 1 | 753.99 | 2.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | in-place contrast stretch | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 2.76 ms | 1 | 750.90 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 2.98 ms | 1 | 695.19 | 2.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | GREY | R8 | Native | n/a | 1920x1080 | 1 | 2.86 ms | 1 | 725.78 | 2.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | in-place min/max normalization | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 2.90 ms | 1 | 714.61 | 2.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 1920x1080 | 1 | 649.04 us | 0 | 3194.87 | 649.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 1920x1080 | 1 | 700.04 us | 0 | 2962.12 | 700.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 660.43 us | 0 | 3139.77 | 660.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | R8 | R8 | Native | n/a | 1920x1080 | 1 | 616.18 ms | 297 | 3.37 | 616.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | GREY | R8 | Native | n/a | 1920x1080 | 1 | 619.74 ms | 298 | 3.35 | 619.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 614.97 ms | 296 | 3.37 | 614.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 617.14 ms | 297 | 3.36 | 617.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 739.79 ms | 356 | 2.80 | 739.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 744.38 ms | 358 | 2.79 | 744.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 731.45 ms | 352 | 2.83 | 731.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 741.42 ms | 357 | 2.80 | 741.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 744.98 ms | 359 | 2.78 | 744.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | bilateral filter | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 734.99 ms | 354 | 2.82 | 734.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | R8 | R8 | Native | n/a | 1920x1080 | 1 | 362.72 ms | 174 | 5.72 | 362.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | GREY | R8 | Native | n/a | 1920x1080 | 1 | 367.19 ms | 177 | 5.65 | 367.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 366.00 ms | 176 | 5.67 | 366.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 360.78 ms | 173 | 5.75 | 360.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 413.48 ms | 199 | 5.01 | 413.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 417.64 ms | 201 | 4.97 | 417.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 410.34 ms | 197 | 5.05 | 410.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 408.54 ms | 197 | 5.08 | 408.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 413.05 ms | 199 | 5.02 | 413.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | windowed local rank filter | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 410.02 ms | 197 | 5.06 | 410.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | R8 | R8 | Native | n/a | 1920x1080 | 1 | 397.81 ms | 191 | 5.21 | 397.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | GREY | R8 | Native | n/a | 1920x1080 | 1 | 401.70 ms | 193 | 5.16 | 401.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 401.23 ms | 193 | 5.17 | 401.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 404.43 ms | 195 | 5.13 | 404.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 464.37 ms | 223 | 4.47 | 464.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 456.07 ms | 219 | 4.55 | 456.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 452.22 ms | 218 | 4.59 | 452.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 459.08 ms | 221 | 4.52 | 459.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 463.14 ms | 223 | 4.48 | 463.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | local speckle denoise filter | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 449.23 ms | 216 | 4.62 | 449.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | R8 | R8 | Native | n/a | 1920x1080 | 1 | 1366.89 ms | 659 | 1.52 | 1366.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | GREY | R8 | Native | n/a | 1920x1080 | 1 | 1363.08 ms | 657 | 1.52 | 1363.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 1360.79 ms | 656 | 1.52 | 1360.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1372.50 ms | 661 | 1.51 | 1372.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1628.55 ms | 785 | 1.27 | 1628.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1625.67 ms | 783 | 1.28 | 1625.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1606.73 ms | 774 | 1.29 | 1606.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1609.71 ms | 776 | 1.29 | 1609.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1615.72 ms | 779 | 1.28 | 1615.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | difference of Gaussian blurs | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 1604.76 ms | 773 | 1.29 | 1604.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | R8 | R8 | Native | n/a | 1920x1080 | 1 | 370.51 ms | 178 | 5.60 | 370.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | GREY | R8 | Native | n/a | 1920x1080 | 1 | 368.97 ms | 177 | 5.62 | 368.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 377.10 ms | 181 | 5.50 | 377.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 371.91 ms | 179 | 5.58 | 371.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 439.32 ms | 211 | 4.72 | 439.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 438.26 ms | 211 | 4.73 | 438.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 436.28 ms | 210 | 4.75 | 436.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 438.15 ms | 211 | 4.73 | 438.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 446.08 ms | 215 | 4.65 | 446.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | Gaussian blur plus Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 434.91 ms | 209 | 4.77 | 434.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | R8 | R8 | Native | n/a | 1920x1080 | 1 | 9.20 ms | 4 | 225.49 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | GREY | R8 | Native | n/a | 1920x1080 | 1 | 8.66 ms | 4 | 239.53 | 8.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | gradient non-maximum suppression | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 8.72 ms | 4 | 237.78 | 8.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | R8 | R8 | Native | n/a | 1920x1080 | 1 | 62.39 ms | 30 | 33.24 | 62.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | GREY | R8 | Native | n/a | 1920x1080 | 1 | 61.85 ms | 29 | 33.53 | 61.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 62.30 ms | 30 | 33.28 | 62.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 64.12 ms | 30 | 32.34 | 64.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 71.47 ms | 34 | 29.01 | 71.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 72.91 ms | 35 | 28.44 | 72.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 71.48 ms | 34 | 29.01 | 71.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 69.16 ms | 33 | 29.98 | 69.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 69.49 ms | 33 | 29.84 | 69.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | owned luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 68.94 ms | 33 | 30.08 | 68.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | R8 | R8 | Native | n/a | 1920x1080 | 1 | 622.35 us | 0 | 3331.89 | 622.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | GREY | R8 | Native | n/a | 1920x1080 | 1 | 661.91 us | 0 | 3132.75 | 661.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma LUT correction | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 635.67 us | 0 | 3262.07 | 635.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 1.29 ms | 0 | 1609.69 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 1 | 1.31 ms | 0 | 1583.19 | 1.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | in-place histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 1.32 ms | 0 | 1576.13 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | R8 | R8 | Native | n/a | 1920x1080 | 1 | 384.90 ms | 185 | 5.39 | 384.90 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | GREY | R8 | Native | n/a | 1920x1080 | 1 | 385.30 ms | 185 | 5.38 | 385.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 385.09 ms | 185 | 5.38 | 385.09 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 384.97 ms | 185 | 5.39 | 384.97 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 389.48 ms | 187 | 5.32 | 389.48 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 385.09 ms | 185 | 5.38 | 385.09 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 384.29 ms | 185 | 5.40 | 384.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 383.85 ms | 185 | 5.40 | 383.85 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 385.43 ms | 185 | 5.38 | 385.43 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 389.23 ms | 187 | 5.33 | 389.23 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 1920x1080 | 1 | 389.94 ms | 188 | 5.32 | 389.94 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 1920x1080 | 1 | 394.02 ms | 190 | 5.26 | 394.02 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 381.30 ms | 183 | 5.44 | 381.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 385.82 ms | 186 | 5.37 | 385.82 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 390.81 ms | 188 | 5.31 | 390.81 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 381.58 ms | 184 | 5.43 | 381.58 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 384.93 ms | 185 | 5.39 | 384.93 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 389.08 ms | 187 | 5.33 | 389.08 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 384.95 ms | 185 | 5.39 | 384.95 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 1 | 389.44 ms | 187 | 5.32 | 389.44 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 66.98 ms | 32 | 30.96 | 66.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 1 | 65.19 ms | 31 | 31.81 | 65.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local contrast limited histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 1 | 65.01 ms | 31 | 31.90 | 65.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
